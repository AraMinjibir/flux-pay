use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct JournalLine {
    pub journal_id: Uuid,
    pub reference: String,
    pub source_type: String,
    pub event_type: String,
    pub description: String,
    pub currency: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub posted_at: Option<DateTime<Utc>>,
    pub line_number: i16,
    pub account_code: String,
    pub account_name: String,
    pub amount: i64,
    pub direction: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JournalEntryView {
    pub line_number: i16,
    pub account_code: String,
    pub account_name: String,
    pub amount: i64,
    pub direction: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct JournalView {
    pub id: Uuid,
    pub reference: String,
    pub source_type: String,
    pub event_type: String,
    pub description: String,
    pub currency: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub posted_at: Option<DateTime<Utc>>,
    pub entries: Vec<JournalEntryView>,
}

pub fn group_journal_lines(lines: Vec<JournalLine>) -> Vec<JournalView> {
    let mut journals: Vec<JournalView> = Vec::new();

    for line in lines {
        let entry = JournalEntryView {
            line_number: line.line_number,
            account_code: line.account_code,
            account_name: line.account_name,
            amount: line.amount,
            direction: line.direction,
        };

        match journals.last_mut() {
            Some(current) if current.id == line.journal_id => current.entries.push(entry),
            _ => journals.push(JournalView {
                id: line.journal_id,
                reference: line.reference,
                source_type: line.source_type,
                event_type: line.event_type,
                description: line.description,
                currency: line.currency,
                status: line.status,
                created_at: line.created_at,
                posted_at: line.posted_at,
                entries: vec![entry],
            }),
        }
    }

    journals
}
