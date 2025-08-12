use lambda_runtime::{Context, Error};
use log::{self, error, info};

use invite_dao::{invites_by_status_from_db, upsert_invites};
use serde::{Deserialize, Serialize};
use chrono::{Utc, SecondsFormat, DateTime};

const STATUS: &'static str = "AWAITING_WALKTHROUGH";
const UPDATED_STATUS: &'static str = "LEFT_WALKTHROUGH";


#[cfg(test)]
mod tests {
    use crate::{my_handler, EmptyRequest};
    use lambda_runtime::Context;


    #[tokio::test]
    async fn update_invite_test() {

        let request = EmptyRequest {};

        let update_invite_result = my_handler(request, Context::default()).await;
        let response = update_invite_result.as_ref().unwrap();
        assert_eq!(update_invite_result.is_ok(), true);
        assert_eq!(response, &"OK".to_string());
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct EmptyRequest {}

pub async fn my_handler(_request: EmptyRequest, c: Context) -> Result<String, Error> {
    info!("RequestId: {} updating items with the wrong status", c.request_id);
    let invite_result = invites_by_status_from_db(&STATUS.to_string()).await;

    if invite_result.as_ref().is_err() {
        error!("Failed to fetch all invites {}", c.request_id);
        return Err(Error::from("Generic, unknown error"));
    }
    let invites = invite_result.as_ref().unwrap().to_owned();
    for mut invite in invites.into_iter() {
        if is_overdue(&invite.modified_at) {
            invite.status = UPDATED_STATUS.to_string();
            invite.modified_at = Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true);
            invite.modified_by = "lambda status updater".to_string();

            let invite_result = upsert_invites(&invite).await;
            if invite_result.as_ref().is_err() {
                error!("Failed to update/insert invite for request {}", c.request_id);
                error!("Error: {}", invite_result.as_ref().err().as_ref().unwrap().to_string());
                return Err(Error::from("Generic, unknown error"));
            }
        }
    }

    Ok("OK".to_string())
}

fn is_overdue(modified_at: &String) -> bool {
    let datetime = DateTime::parse_from_rfc3339(modified_at).unwrap();
    let duration = Utc::now().signed_duration_since(datetime);
    duration.num_minutes() > 30
}