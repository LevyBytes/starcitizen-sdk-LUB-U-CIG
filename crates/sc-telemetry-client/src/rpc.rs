// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

//! The two unary RPCs; each takes `&Link` so the caller can drop the channel when the stream dies.

use crate::{ClientError, Link};
use sc_telemetry_proto::v1::{
    game_telemetry_service_client::GameTelemetryServiceClient, ListTriggerableActionsRequest,
    TriggerGameActionRequest, TriggerGameActionStatus, TriggerableAction,
};

/// Asks the game for its allowlist: the actions that [`trigger_game_action`] can fire.
///
/// Returns [`ClientError::Unauthenticated`] when the game rejects the passphrase, and
/// [`ClientError::Rpc`] for any other gRPC failure.
pub async fn list_triggerable_actions(link: &Link) -> Result<Vec<TriggerableAction>, ClientError> {
    let mut client = GameTelemetryServiceClient::new(link.clone());
    let response = client
        .list_triggerable_actions(ListTriggerableActionsRequest {})
        .await?;
    Ok(response.into_inner().actions)
}

/// Fire one allowlisted action; `hold_ms` (holdable actions only, game-clamped) releases it that long after.
///
/// `hold_ms` is in milliseconds; `Some(0)` is the same as `None`. The returned status tells whether
/// the game fired the action. Returns [`ClientError::Unauthenticated`] when the game rejects the
/// passphrase, and [`ClientError::Rpc`] for any other gRPC failure.
pub async fn trigger_game_action(
    link: &Link,
    action_name: &str,
    hold_ms: Option<u32>,
) -> Result<TriggerGameActionStatus, ClientError> {
    let mut client = GameTelemetryServiceClient::new(link.clone());
    let response = client
        .trigger_game_action(TriggerGameActionRequest {
            action_name: action_name.to_owned(),
            hold_ms: hold_ms.filter(|ms| *ms > 0),
        })
        .await?;

    Ok(response.into_inner().status())
}
