use common_lambda::{APIGatewayV2ProxyRequestEvent, ApiGatewayProxyResponse, ResultsPage, successful_response_from_body};
use lambda_runtime::{Context, Error};
use log::{error, info};
use rusoto_dynamodb::AttributeValue;
use serde::{Serialize, Deserialize};
use team_dao::list_teams_by_brand;
use team_dto::Team;
use std::collections::HashMap;

#[cfg(test)]
mod tests {

    use crate::{my_handler, ResponseBody};
    use common_lambda::{APIGatewayV2ProxyRequestEvent, APIGatewayV2ProxyRequestContext, request_identity_for_testing};
    use lambda_runtime::Context;
    use std::collections::HashMap;

    #[tokio::test]
    async fn my_handler_test() {
        let brand = "65c50009-143d-4325-a40a-78aebff5e43b";
        let limit = 20;
        let start_key = "d19921f1-0323-4fde-a904-21c64213e1e0";

        let mut path_parameters = HashMap::new();
        path_parameters.insert("brand".to_string(), brand.to_string());

        let mut query_string_parameters = HashMap::new();
        query_string_parameters.insert("limit".to_string(), limit.to_string());
        query_string_parameters.insert("startKey".to_string(), start_key.to_string());

        let request = APIGatewayV2ProxyRequestEvent {
            resource: None,
            path: None,
            http_method: None,
            headers: Default::default(),
            multi_value_headers: Default::default(),
            query_string_parameters,
            multi_value_query_string_parameters: Default::default(),
            path_parameters,
            stage_variables: Default::default(),
            request_context: APIGatewayV2ProxyRequestContext {
                account_id: None,
                resource_id: None,
                stage: None,
                request_id: None,
                identity: request_identity_for_testing(),
                resource_path: None,
                authorizer: Default::default(),
                http_method: None,
                apiid: None,
                connected_at: 0,
                connection_id: None,
                domain_name: None,
                error: None,
                event_type: None,
                extended_request_id: None,
                integration_latency: None,
                message_direction: None,
                request_time: None,
                request_time_epoch: 0,
                route_key: None,
                status: None
            },
            body: None,
            is_base64_encoded: None
        };

        let handler_result = my_handler(request, Context::default()).await;
        assert_eq!(handler_result.is_ok(), true);

        let response = handler_result.unwrap();
        let response_body: ResponseBody = serde_json::from_str(response.body.unwrap().as_str()).unwrap();
        let teams = response_body.teams;
        assert_eq!(teams.is_empty(), false);
        for team in teams {
            assert_eq!(team.brand, brand.to_string());
        }

        let results_page = response_body.results_page;
        assert_eq!(results_page.count.unwrap() <= 25, true);
    }
}

pub async fn my_handler(request: APIGatewayV2ProxyRequestEvent, c: Context) -> Result<ApiGatewayProxyResponse, Error> {
    info!("RequestId: {} get request with path '{}'", &c.request_id, &request.path.unwrap_or_else(|| "".to_string()));
    let brand = request.path_parameters.get("brand").unwrap().to_string();
    info!("RequestId: {} get team list with brand {}", &c.request_id, &brand);

    let limit = request.query_string_parameters.get("limit").map(|l| {
        l.parse::<i64>().unwrap_or(25)
    }).unwrap_or(25);
    let start_key = request.query_string_parameters.get("startKey").map(|id| {
        let mut keys = HashMap::new();
        keys.insert("brand".to_string(), AttributeValue {
            s: Some(brand.to_string()),
            ..Default::default()
        });
        keys.insert("id".to_string(), AttributeValue {
            s: Some(id.to_string()),
            ..Default::default()
        });

        keys
    });

    let teams_result = list_teams_by_brand(&brand, limit, start_key).await;
    if let Err(e) = teams_result {
        error!("RequestId: {} error when getting team list with brand {}", &c.request_id, &brand);
        error!("RequestId: {} Error: {}", &c.request_id, e);
        return Err(Error::from("Element not found"));
    }

    let teams_output = teams_result.unwrap();
    let response_body = ResponseBody {
        teams: teams_output.0,
        results_page: teams_output.1,
    };
    let response_body = serde_json::to_string(&response_body).unwrap();
    let response = successful_response_from_body(&response_body);

    Ok(response)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct ResponseBody {
    pub teams: Vec<Team>,
    pub results_page: ResultsPage,
}

