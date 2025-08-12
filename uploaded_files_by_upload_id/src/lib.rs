use lambda_runtime::{Error, LambdaEvent};
use log::info;
use serde::{Serialize, Deserialize};
use uploaded_file_dao::uploaded_files_by_upload_id;
use uploaded_file_dto::UploadedFile;

#[cfg(test)]
mod tests {
    use crate::{my_handler, Request};
    use lambda_runtime::{Context, LambdaEvent, Service, service_fn};

    #[tokio::test]
    async fn my_handler_test() {
        let upload_id = "c7539a68-93d1-4ad6-832f-4e9650095875".to_string();
        let request = Request {
            upload_id: upload_id.to_string(),
        };

        let mut service = service_fn(my_handler);
        let handler_result = service.call(
            LambdaEvent::new(request, Context::default())
        ).await;

        dbg!(&handler_result);
        assert_eq!(handler_result.is_ok(), true);

        let uploaded_files = handler_result.unwrap();
        assert_eq!(uploaded_files.is_empty(), false);
        for uploaded_file in uploaded_files {
            assert_eq!(uploaded_file.key.contains(&upload_id), true);

            let files = uploaded_file.files;
            for file in files {
                assert_eq!(file.contains(&upload_id), true);
            }

            println!("File: {}", uploaded_file.key);
            assert_eq!(uploaded_file.metadata.get(&"converted".to_string()).is_some(), true);
            assert_eq!(uploaded_file.metadata.get(&"converted".to_string()).unwrap(), "true");
            if uploaded_file.key.ends_with(&".pdf".to_string()) {
                assert_eq!(uploaded_file.metadata.get(&"total_pages".to_string()).is_some(), true);
            }
        }
    }
}

pub async fn my_handler(event: LambdaEvent<Request>) -> Result<Vec<UploadedFile>, Error> {
    let (request, c) = event.into_parts();
    info!("RequestId: {} fetch uploaded files for upload_id {}", &c.request_id, &request.upload_id);
    let uploaded_result = uploaded_files_by_upload_id(&request.upload_id).await;
    let uploaded_files = uploaded_result.unwrap_or_else(|_| vec![]);
    Ok(uploaded_files)
}

#[derive(Serialize, Deserialize, Debug, Clone)]
#[serde(rename_all = "camelCase")]
pub struct Request {
    upload_id: String,
}


