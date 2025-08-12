aws lambda create-function --function-name lambda-searchForProductsV3 \
  --handler doesnt.matter \
  --zip-file fileb://./lambda.zip \
  --runtime provided \
  --role arn:aws:iam::536695592219:role/lambda-execute \
  --environment Variables={RUST_BACKTRACE=1} \
  --tracing-config Mode=Active
  
aws lambda invoke --function-name lambda-searchForProductsV3 \
  --payload '{"keywords": "IWC"}' \
  output.json  