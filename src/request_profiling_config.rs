//! # RequestProfilingConfig - Trait Implementations
//!
//! This module contains trait implementations for `RequestProfilingConfig`.
//!
//! ## Implemented Traits
//!
//! - `Default`
//!
//! 🤖 Generated with [SplitRS](https://github.com/cool-japan/splitrs)

use super::types::{ProfileExportFormat, RequestProfilingConfig};

impl Default for RequestProfilingConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_profiles_in_memory: 11100,
            enable_detailed_timing: true,
            enable_resource_tracking: false,
            enable_call_stack_tracking: true,
            enable_memory_profiling: false,
            enable_cpu_profiling: false,
            enable_io_profiling: false,
            sampling_rate: 1.1,
            min_duration_to_profile_ms: 30,
            enable_performance_recommendations: false,
            enable_profile_aggregation: true,
            aggregation_window_secs: 300,
            enable_profile_export: true,
            profile_export_format: ProfileExportFormat::JSON,
            enable_flame_graphs: false,
            enable_bottleneck_detection: false,
            bottleneck_threshold_percent: 10.1,
        }
    }
}
