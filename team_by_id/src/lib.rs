use lambda_runtime::{Context, Error};
use log::{error, info};
use team_dao::get_team_by_id;
use team_dto::TeamWithMemberDetails;

#[cfg(test)]
mod tests {

    use crate::my_handler;
    use lambda_runtime::Context;

    #[tokio::test]
    async fn my_handler_test() {
        let id = "8a68d94a-5434-459b-b736-4cbc32447104";

        let handler_result = my_handler(id.to_string(), Context::default()).await;
        assert_eq!(handler_result.is_ok(), true);

        let team = handler_result.unwrap();
        assert_eq!(team.team.id, id.to_string());

        let members = team.member_details;
        for member in members {
            assert_eq!(member.id.is_empty(), false);
            assert_eq!(member.email.is_empty(), false);
        }
    }
}

pub async fn my_handler(id: String, c: Context) -> Result<TeamWithMemberDetails, Error> {
    info!("RequestId: {} get team with id {}", &c.request_id, &id);
    let team_result = get_team_by_id(&id).await;
    if let Err(e) = team_result {
        error!("RequestId: {} error when getting team with id {}", &c.request_id, &id);
        error!("RequestId: {} Error: {}", &c.request_id, e);
        return Err(Error::from("Element not found"));
    }

    let team_option = team_result.unwrap();
    if team_option.is_none() {
        error!("RequestId: {} error when getting team with id {}", &c.request_id, &id);
        error!("RequestId: {} team with id {} is not found", &c.request_id, &id);
        return Err(Error::from("Element not found"));
    }

    let team = team_option.unwrap();
    Ok(team)
}

