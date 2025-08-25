use super::{Segment, SegmentData};
use crate::config::{InputData, SegmentId};
use std::collections::HashMap;
use std::process::Command;
use std::time::Duration;

pub struct CustomSegment {
    id: String,
    command: String,
    timeout: Duration,
    on_error: String,
}

impl CustomSegment {
    pub fn new(id: String, command: String, timeout_ms: Option<u64>, on_error: Option<String>) -> Self {
        let timeout = Duration::from_millis(timeout_ms.unwrap_or(2000)); // Default 2 seconds
        let on_error = on_error.unwrap_or_else(|| "ERR".to_string());
        
        Self {
            id,
            command,
            timeout,
            on_error,
        }
    }

    fn execute_command(&self, working_dir: &str) -> Option<String> {
        // Use shell to execute the command for better compatibility with pipes, etc.
        let shell_cmd = if cfg!(target_os = "windows") {
            ("cmd", "/C")
        } else {
            ("sh", "-c")
        };

        let output = Command::new(shell_cmd.0)
            .arg(shell_cmd.1)
            .arg(&self.command)
            .current_dir(working_dir)
            .output();

        match output {
            Ok(output) => {
                if output.status.success() {
                    let stdout = String::from_utf8(output.stdout)
                        .unwrap_or_default()
                        .trim()
                        .to_string();
                    
                    if stdout.is_empty() {
                        None // Don't display segment if command returns empty
                    } else {
                        Some(stdout)
                    }
                } else {
                    // Command failed, show error text
                    Some(self.on_error.clone())
                }
            }
            Err(_) => {
                // Command execution failed, show error text  
                Some(self.on_error.clone())
            }
        }
    }
}

impl Segment for CustomSegment {
    fn collect(&self, input: &InputData) -> Option<SegmentData> {
        let result = self.execute_command(&input.workspace.current_dir)?;
        
        let mut metadata = HashMap::new();
        metadata.insert("command".to_string(), self.command.clone());
        metadata.insert("working_dir".to_string(), input.workspace.current_dir.clone());
        metadata.insert("timeout_ms".to_string(), self.timeout.as_millis().to_string());

        Some(SegmentData {
            primary: result,
            secondary: String::new(),
            metadata,
        })
    }

    fn id(&self) -> SegmentId {
        SegmentId::Custom(self.id.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{Model, Workspace};

    #[test]
    fn test_custom_segment_basic() {
        let segment = CustomSegment::new(
            "test".to_string(),
            "echo hello".to_string(),
            Some(1000),
            Some("failed".to_string()),
        );
        
        let input = InputData {
            model: Model { display_name: "test".to_string() },
            workspace: Workspace { current_dir: ".".to_string() },
            transcript_path: "test.json".to_string(),
        };

        let result = segment.collect(&input);
        assert!(result.is_some());
        
        let data = result.unwrap();
        assert_eq!(data.primary, "hello");
        assert_eq!(segment.id(), SegmentId::Custom("test".to_string()));
    }

    #[test]
    fn test_custom_segment_error_handling() {
        let segment = CustomSegment::new(
            "test".to_string(),
            "false".to_string(), // Command that always fails
            Some(1000),
            Some("FAIL".to_string()),
        );
        
        let input = InputData {
            model: Model { display_name: "test".to_string() },
            workspace: Workspace { current_dir: ".".to_string() },
            transcript_path: "test.json".to_string(),
        };

        let result = segment.collect(&input);
        assert!(result.is_some());
        
        let data = result.unwrap();
        assert_eq!(data.primary, "FAIL");
    }

    #[test]
    fn test_custom_segment_empty_output() {
        let segment = CustomSegment::new(
            "test".to_string(),
            "echo -n".to_string(), // Empty output
            Some(1000),
            None,
        );
        
        let input = InputData {
            model: Model { display_name: "test".to_string() },
            workspace: Workspace { current_dir: ".".to_string() },
            transcript_path: "test.json".to_string(),
        };

        let result = segment.collect(&input);
        assert!(result.is_none()); // Should return None for empty output
    }
}