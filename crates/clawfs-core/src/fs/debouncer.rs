//! Event debouncing for file system watcher

use crate::error::Result;
use crate::fs::FileEvent;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender};
use tokio::time::{sleep, timeout};
use tracing::{debug, trace};

/// Event debouncer to handle rapid file changes
pub struct EventDebouncer {
    /// Events waiting to be processed
    pending_events: HashMap<PathBuf, (FileEvent, Instant)>,
    
    /// Debounce interval
    debounce_interval: Duration,
    
    /// Maximum wait time for an event
    max_wait_time: Duration,
    
    /// Whether the debouncer is running
    running: bool,
}

impl EventDebouncer {
    /// Create a new event debouncer
    pub fn new(debounce_ms: u64) -> Self {
        let debounce_interval = Duration::from_millis(debounce_ms);
        let max_wait_time = Duration::from_millis(debounce_ms * 10); // 10x debounce interval
        
        Self {
            pending_events: HashMap::new(),
            debounce_interval,
            max_wait_time,
            running: false,
        }
    }
    
    /// Process an incoming event
    pub fn process_event(&mut self, event: FileEvent) -> Option<FileEvent> {
        let path = event.path().to_path_buf();
        let now = Instant::now();
        
        trace!("Processing event for path: {}", path.display());
        
        // Check if we have a pending event for this path
        if let Some((pending_event, timestamp)) = self.pending_events.get(&path) {
            let elapsed = now.duration_since(*timestamp);
            
            // If event is too old, process it immediately
            if elapsed > self.max_wait_time {
                trace!("Pending event is too old, processing immediately");
                self.pending_events.remove(&path);
                return Some(event);
            }
            
            // Merge events if possible
            let merged_event = self.merge_events(pending_event, &event);
            self.pending_events.insert(path, (merged_event, now));
            
            trace!("Event merged with pending event");
            None
        } else {
            // New event, store it for debouncing
            self.pending_events.insert(path, (event, now));
            trace!("Event stored for debouncing");
            None
        }
    }
    
    /// Get events that are ready to be processed
    pub fn get_ready_events(&mut self) -> Vec<FileEvent> {
        let now = Instant::now();
        let mut ready_events = Vec::new();
        
        // Collect events that have waited long enough
        let mut to_remove = Vec::new();
        
        for (path, (event, timestamp)) in &self.pending_events {
            let elapsed = now.duration_since(*timestamp);
            
            if elapsed >= self.debounce_interval {
                ready_events.push(event.clone());
                to_remove.push(path.clone());
            }
        }
        
        // Remove processed events
        for path in to_remove {
            self.pending_events.remove(&path);
        }
        
        if !ready_events.is_empty() {
            trace!("Returning {} ready events", ready_events.len());
        }
        
        ready_events
    }
    
    /// Merge two events for the same path
    fn merge_events(&self, existing: &FileEvent, new: &FileEvent) -> FileEvent {
        match (existing, new) {
            // Create + Modify = Create (with latest content)
            (FileEvent::Created(_), FileEvent::Modified(_)) => new.clone(),
            
            // Modify + Modify = Modify (latest)
            (FileEvent::Modified(_), FileEvent::Modified(_)) => new.clone(),
            
            // Create/Modify + Delete = Delete
            (FileEvent::Created(_), FileEvent::Deleted(_)) => new.clone(),
            (FileEvent::Modified(_), FileEvent::Deleted(_)) => new.clone(),
            
            // Rename + Modify = Rename (with modified content)
            (FileEvent::Renamed(old, _), FileEvent::Modified(new_path)) => {
                if new_path == &existing.path() {
                    FileEvent::Renamed(old.clone(), new_path.clone())
                } else {
                    new.clone()
                }
            }
            
            // For other combinations, prefer the newer event
            _ => new.clone(),
        }
    }
    
    /// Clear all pending events
    pub fn clear(&mut self) {
        self.pending_events.clear();
        trace!("Cleared all pending events");
    }
    
    /// Get the number of pending events
    pub fn pending_count(&self) -> usize {
        self.pending_events.len()
    }
}

/// Async event debouncer with channel support
pub struct AsyncEventDebouncer {
    /// Input receiver for raw events
    input_receiver: UnboundedReceiver<Result<FileEvent>>,
    
    /// Output sender for debounced events
    output_sender: UnboundedSender<Result<FileEvent>>,
    
    /// Debouncer instance
    debouncer: EventDebouncer,
    
    /// Task handle
    task_handle: Option<tokio::task::JoinHandle<()>>,
}

impl AsyncEventDebouncer {
    /// Create a new async event debouncer
    pub fn new(
        input_receiver: UnboundedReceiver<Result<FileEvent>>,
        output_sender: UnboundedSender<Result<FileEvent>>,
        debounce_ms: u64,
    ) -> Self {
        Self {
            input_receiver,
            output_sender,
            debouncer: EventDebouncer::new(debounce_ms),
            task_handle: None,
        }
    }
    
    /// Start the async debouncer
    pub fn start(&mut self) {
        if self.task_handle.is_some() {
            return;
        }
        
        let mut input_receiver = std::mem::replace(&mut self.input_receiver, tokio::sync::mpsc::unbounded_channel().1);
        let output_sender = self.output_sender.clone();
        let mut debouncer = EventDebouncer::new(self.debouncer.debounce_interval.as_millis() as u64);
        
        let task = tokio::spawn(async move {
            debug!("Async event debouncer started");
            
            loop {
                tokio::select! {
                    // Receive new event
                    Some(event_result) = input_receiver.recv() => {
                        match event_result {
                            Ok(event) => {
                                // Process event through debouncer
                                if let Some(debounced_event) = debouncer.process_event(event) {
                                    // Send immediately debounced event
                                    if output_sender.send(Ok(debounced_event)).is_err() {
                                        break; // Channel closed
                                    }
                                }
                            }
                            Err(e) => {
                                // Forward error
                                let _ = output_sender.send(Err(e));
                            }
                        }
                    }
                    
                    // Check for ready events
                    _ = sleep(Duration::from_millis(50)) => {
                        let ready_events = debouncer.get_ready_events();
                        for event in ready_events {
                            if output_sender.send(Ok(event)).is_err() {
                                break; // Channel closed
                            }
                        }
                    }
                }
            }
            
            debug!("Async event debouncer stopped");
        });
        
        self.task_handle = Some(task);
    }
    
    /// Stop the async debouncer
    pub async fn stop(&mut self) -> Result<()> {
        if let Some(task) = self.task_handle.take() {
            task.abort();
            let _ = task.await; // Ignore result since we aborted it
        }
        
        Ok(())
    }
    
    /// Check if the debouncer is running
    pub fn is_running(&self) -> bool {
        self.task_handle.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;
    use std::fs;
    
    #[test]
    fn test_event_debouncer_basic() {
        let mut debouncer = EventDebouncer::new(100); // 100ms debounce
        
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        
        // Create event
        let create_event = FileEvent::Created(file_path.clone());
        assert!(debouncer.process_event(create_event).is_none());
        assert_eq!(debouncer.pending_count(), 1);
        
        // Immediately check for ready events (should be none)
        let ready = debouncer.get_ready_events();
        assert!(ready.is_empty());
        
        // Wait a bit and check again (simulate time passing)
        // Note: In real tests, we'd use a mock clock
        std::thread::sleep(Duration::from_millis(150));
        
        // Now events should be ready
        let ready = debouncer.get_ready_events();
        assert_eq!(ready.len(), 1);
        assert_eq!(debouncer.pending_count(), 0);
    }
    
    #[test]
    fn test_event_merging() {
        let mut debouncer = EventDebouncer::new(100);
        
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        
        // Create + Modify should merge to Create
        let create_event = FileEvent::Created(file_path.clone());
        let modify_event = FileEvent::Modified(file_path.clone());
        
        assert!(debouncer.process_event(create_event).is_none());
        assert!(debouncer.process_event(modify_event).is_none());
        
        // Should only have one pending event (merged)
        assert_eq!(debouncer.pending_count(), 1);
        
        // Create + Delete should merge to Delete
        debouncer.clear();
        
        let create_event = FileEvent::Created(file_path.clone());
        let delete_event = FileEvent::Deleted(file_path.clone());
        
        assert!(debouncer.process_event(create_event).is_none());
        let result = debouncer.process_event(delete_event);
        
        // Delete should be processed immediately (overrides create)
        assert!(result.is_some());
        if let Some(event) = result {
            match event {
                FileEvent::Deleted(_) => (), // Expected
                _ => panic!("Expected Delete event"),
            }
        }
    }
    
    #[tokio::test]
    async fn test_async_debouncer() {
        let (input_sender, input_receiver) = tokio::sync::mpsc::unbounded_channel();
        let (output_sender, mut output_receiver) = tokio::sync::mpsc::unbounded_channel();
        
        let mut async_debouncer = AsyncEventDebouncer::new(input_receiver, output_sender, 50);
        async_debouncer.start();
        
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test.txt");
        
        // Send create event
        let create_event = FileEvent::Created(file_path.clone());
        input_sender.send(Ok(create_event)).unwrap();
        
        // Should not receive immediately (debouncing)
        let result = timeout(Duration::from_millis(10), output_receiver.recv()).await;
        assert!(result.is_err()); // Timeout expected
        
        // Wait for debounce interval
        sleep(Duration::from_millis(100)).await;
        
        // Now should receive the event
        let result = timeout(Duration::from_millis(10), output_receiver.recv()).await;
        assert!(result.is_ok());
        
        // Stop debouncer
        async_debouncer.stop().await.unwrap();
    }
}