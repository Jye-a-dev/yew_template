use serde::{Deserialize, Serialize};
use validator::Validate;

use crate::features::example::types::TaskPriority;

/// Form payload validated with `validator` before mutating state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Validate)]
pub struct CreateTaskSchema {
    #[validate(length(min = 3, max = 80, message = "Tiêu đề phải dài từ 3 đến 80 ký tự."))]
    pub title: String,

    #[validate(length(max = 160, message = "Ghi chú không được vượt quá 160 ký tự."))]
    pub notes: String,

    pub priority: TaskPriority,
}

impl CreateTaskSchema {
    pub fn validate_errors(&self) -> Vec<String> {
        match self.validate() {
            Ok(()) => Vec::new(),
            Err(errors) => errors
                .field_errors()
                .values()
                .flat_map(|field_errs| field_errs.iter())
                .filter_map(|err| err.message.as_ref().map(|msg| msg.to_string()))
                .collect(),
        }
    }
}
