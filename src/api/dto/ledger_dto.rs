use std::str::FromStr;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{
    domain::{
        errors::domain_error::DomainError,
        ledger::journal_view::JournalView,
        payment::provider::PaymentProvider,
        services::ledger_service::ProviderSettled,
        shared::{currency::Currency, money::Money},
    },
    infrastructure::repositories::postgress_ledger_repository::AccountBalanceView,
};

#[derive(Debug, Deserialize)]
pub struct RecordProviderSettlementRequest {
    pub settlement_id: Uuid,
    pub provider: String,
    pub currency: String,
    /// Cash that actually arrived in FluxPay's bank account.
    pub received: i64,
    /// Fee the provider withheld, if any.
    pub provider_fee: Option<i64>,
}

#[derive(Debug, Serialize)]
pub struct RecordProviderSettlementResponse {
    pub journal_id: Uuid,
    /// True when this settlement had already been recorded; nothing new was posted.
    pub replayed: bool,
}

impl RecordProviderSettlementRequest {
    pub fn into_event(self) -> Result<ProviderSettled, DomainError> {
        let provider = PaymentProvider::from_str(&self.provider).map_err(|_| {
            DomainError::ValidationError(vec![format!(
                "Unsupported payment provider: {}",
                self.provider
            )])
        })?;
        let currency =
            Currency::from_str(&self.currency).map_err(|_| DomainError::UnsupportedCurrency)?;

        // `Money::new` rejects amounts <= 0, so a zero or negative value is an
        // `InvalidAmount` error. An absent fee is `None`, not zero.
        let received = Money::new(self.received, currency.clone())?;
        let provider_fee = self
            .provider_fee
            .map(|fee| Money::new(fee, currency.clone()))
            .transpose()?;

        Ok(ProviderSettled {
            settlement_id: self.settlement_id,
            provider,
            received,
            provider_fee,
        })
    }
}

#[derive(Debug, Serialize)]
pub struct AccountBalanceResponse {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub account_type: String,
    pub currency: String,
    pub owner_type: String,
    pub owner_id: Option<Uuid>,
    pub parent_account_id: Option<Uuid>,
    /// False for control accounts, whose totals are rolled up from their children.
    pub is_postable: bool,
    pub total_debits: i64,
    pub total_credits: i64,
    /// On the account's normal side, in minor units. Negative means the opposite side.
    pub balance: i64,
}

impl From<AccountBalanceView> for AccountBalanceResponse {
    fn from(v: AccountBalanceView) -> Self {
        Self {
            id: v.id,
            code: v.code,
            name: v.name,
            account_type: v.account_type,
            currency: v.currency,
            owner_type: v.owner_type,
            owner_id: v.owner_id,
            parent_account_id: v.parent_account_id,
            is_postable: v.is_postable,
            total_debits: v.total_debits,
            total_credits: v.total_credits,
            balance: v.balance,
        }
    }
}
#[derive(Debug, Serialize)]
pub struct JournalEntryResponse {
    pub line_number: i16,
    pub account_code: String,
    pub account_name: String,
    pub amount: i64,
    pub direction: String,
}

#[derive(Debug, Serialize)]
pub struct JournalResponse {
    pub id: Uuid,
    pub reference: String,
    pub source_type: String,
    pub event_type: String,
    pub description: String,
    pub currency: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub posted_at: Option<DateTime<Utc>>,
    pub entries: Vec<JournalEntryResponse>,
}

impl From<JournalView> for JournalResponse {
    fn from(v: JournalView) -> Self {
        Self {
            id: v.id,
            reference: v.reference,
            source_type: v.source_type,
            event_type: v.event_type,
            description: v.description,
            currency: v.currency,
            status: v.status,
            created_at: v.created_at,
            posted_at: v.posted_at,
            entries: v
                .entries
                .into_iter()
                .map(|e| JournalEntryResponse {
                    line_number: e.line_number,
                    account_code: e.account_code,
                    account_name: e.account_name,
                    amount: e.amount,
                    direction: e.direction,
                })
                .collect(),
        }
    }
}
