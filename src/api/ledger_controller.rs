use actix_web::{HttpResponse, web};
use uuid::Uuid;

use crate::{
    api::{
        dto::{
            AccountBalanceResponse, JournalResponse, RecordProviderSettlementRequest,
            RecordProviderSettlementResponse,
        },
        errors::api_error::ApiError,
    },
    config::app_state::AppState,
};

pub async fn record_provider_settlement(
    state: web::Data<AppState>,
    body: web::Json<RecordProviderSettlementRequest>,
) -> Result<HttpResponse, ApiError> {
    let event = body.into_inner().into_event()?;

    let posted = state.ledger_service.record_provider_settled(event).await?;

    let response = RecordProviderSettlementResponse {
        journal_id: posted.journal_id,
        replayed: posted.replayed,
    };

    Ok(if posted.replayed {
        HttpResponse::Ok().json(response)
    } else {
        HttpResponse::Created().json(response)
    })
}

/// `GET /ledger/accounts`: every ledger account with its balance, ordered by code.
pub async fn list_account_balances(reader: web::Data<AppState>) -> Result<HttpResponse, ApiError> {
    let accounts: Vec<AccountBalanceResponse> = reader
        .ledger_service
        .list_account_balances()
        .await?
        .into_iter()
        .map(Into::into)
        .collect();

    Ok(HttpResponse::Ok().json(accounts))
}

pub async fn journals_for_source(
    reader: web::Data<AppState>,
    source_id: web::Path<Uuid>,
) -> Result<HttpResponse, ApiError> {
    let source_id = source_id.into_inner();

    let journals: Vec<JournalResponse> = reader
        .ledger_service
        .journals_for_source(source_id)
        .await?
        .into_iter()
        .map(Into::into)
        .collect();

    if journals.is_empty() {
        return Err(ApiError::NotFound(format!(
            "No ledger journals found for source {source_id}"
        )));
    }

    Ok(HttpResponse::Ok().json(journals))
}
