use asset_dao::uploaded_files_by_brand_and_asset_id;
use common_lambda::{ApiGatewayProxyResponse, APIGatewayV2ProxyRequestEvent, LambdaError, successful_response_from_body, unauthorized_response_from_body};
use entitlement_dao::is_authorized_for_brand;
use lambda_runtime::{Error, LambdaEvent};
use log::{error, info};
use serde::{Deserialize, Serialize};

#[cfg(test)]
mod tests {
    use asset_dto::UploadedFile;
    use common_lambda::{create_proxy_request};
    use lambda_runtime::{Context, LambdaEvent, Service, service_fn};

    use crate::{my_handler, Request};

    #[tokio::test]
    async fn uploaded_files_by_brand_and_asset_test() {
        let cognito_identity_id = "ap-southeast-1:30873e40-f5a7-42c3-b519-2433ac586d73".to_string();
        let brand = "8ec3533f-2fea-49b0-8377-6782e5c2c33b".to_string();
        let asset_id = "e7d901e4-a1f5-452a-8c22-df546570ea53".to_string();
        let files_request = Request {
            asset_id: asset_id.to_string(),
            brand,
        };

        let body = serde_json::to_string(&files_request).unwrap();
        let request = create_proxy_request(Some(cognito_identity_id), &body);

        let mut service = service_fn(my_handler);
        let handler_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;

        assert_eq!(handler_result.is_ok(), true);

        dbg!(&handler_result);
        let files: Vec<UploadedFile> = serde_json::from_str(&handler_result.unwrap().body.unwrap()).unwrap();
        assert_eq!(files.is_empty(), false);
        for file in files {
            assert_eq!(file.key.contains(&asset_id), true);

            let pages = file.pages;
            for page in pages {
                assert_eq!(page.contains(&asset_id), true);
            }

            println!("File: {}", file.key);
            assert_eq!(file.metadata.get(&"converted".to_string()).is_some(), true);
            assert_eq!(file.metadata.get(&"converted".to_string()).unwrap(), "true");
            if file.key.ends_with(&".pdf".to_string()) {
                assert_eq!(file.metadata.get(&"total_pages".to_string()).is_some(), true);
            }
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    brand: String,
    asset_id: String,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UploadedFilesResponse {
    pub id: String,
    pub status: String,
    pub status_message: String,
}

pub async fn my_handler(event: LambdaEvent<APIGatewayV2ProxyRequestEvent>) -> Result<ApiGatewayProxyResponse, Error> {
    let (proxy_request, c) = event.into_parts();
    let body = proxy_request.body.unwrap();

    let request: Request = serde_json::from_str(&body).unwrap();
    info!("RequestId: {} fetch scene uploaded files for brand {} and asset_id {}", &c.request_id, &&request.brand,&request.asset_id);

    let cognito_identity_id_option = proxy_request.request_context.identity.cognito_identity_id;
    if cognito_identity_id_option.is_none() {
        error!("RequestId: {} no identity id found to verify claim", &c.request_id);
        return Ok(unauthorized_response_from_body(&LambdaError {
            error_message: "no identity id found to verify claim".to_string(),
            error_type: "identity id from request context".to_string(),
            stack_trace: "".to_string(),
        }));
    }
    let cognito_identity_id = cognito_identity_id_option.unwrap();
    info!("RequestId: {} create asset with identity_id {}", &c.request_id, &cognito_identity_id);

    let authorized = is_authorized_for_brand(&cognito_identity_id, &request.brand).await;
    if !authorized {
        error!("RequestId: {} identity id {} is not authorized for brand {}", &c.request_id, &cognito_identity_id, &request.brand);
        return Ok(unauthorized_response_from_body(&LambdaError {
            error_message: "Identity id is not authorized for brand".to_string(),
            error_type: "is_authorized_for_brand".to_string(),
            stack_trace: "".to_string(),
        }));
    }

    let uploaded_result = uploaded_files_by_brand_and_asset_id(&request.brand, &request.asset_id).await;
    let uploaded_files = uploaded_result.unwrap_or_else(|_| vec![]);

    let response_body = serde_json::to_string(&uploaded_files).unwrap();
    let response = successful_response_from_body(&response_body);
    Ok(response)
}



