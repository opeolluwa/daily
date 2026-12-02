use chrono::Utc;
use sea_orm::ActiveValue::Set;
use serde::{Deserialize, Serialize};
use ulid::Ulid;

use crate::entities::{self, whiteboards::ActiveModel};

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[ts(rename_all = "camelCase")]
#[ts(export, export_to = "whiteboards.ts")]
pub struct CreateWhiteboard {
    pub title: Option<String>,
    pub payload: Option<serde_json::Value>,
    pub workspace_identifier: Option<String>,
}

impl Into<entities::whiteboards::ActiveModel> for CreateWhiteboard {
    fn into(self) -> entities::whiteboards::ActiveModel {
        ActiveModel {
            identifier: Set(Ulid::generate().to_string()),
            title: Set(self.title),
            payload: Set(self.payload),
            created_at: Set(Utc::now().fixed_offset()),
            updated_at: Set(Utc::now().fixed_offset()),
            workspace_identifier: Set(self.workspace_identifier),
            deleted_at: Set(None),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, ts_rs::TS)]
#[ts(rename_all = "camelCase")]
#[ts(export, export_to = "whiteboards.ts")]
pub struct UpdateWhiteboard {
    pub title: Option<String>,
    pub payload: Option<serde_json::Value>,
}
