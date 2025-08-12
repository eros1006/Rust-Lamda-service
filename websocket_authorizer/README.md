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



use wscat to connect to websocket:

wscat -c wss://6kdn2d1h5h.execute-api.ap-southeast-1.amazonaws.com/prod -H "signature:6d118306169d1979a2e5cbe77ec47e7916e990d3ceeb267020467791c77e7972" -H "timestamp:1612024995881" -H "deviceId:123456789"


subscribe
{"requestId":"4163546354765","action":"subscribe","deviceId":"123456789"}

77d4bbe4ce7dac52

{"requestId":"4163546354765","action":"subscribe","type":"SSP"}

{"requestId":"4163546354765","action" :"subscribe","type":"Bolt"}

apk
{"requestId": "356455347", "action": "requestApk"}


{"requestId": "3564553uj72", "action": "requestCredentials"}

{"requestId": "21387632187342", "action": "ping", "status": "AVAILABLE"}

awscurl -XPOST https://wii4lu121a.execute-api.ap-southeast-1.amazonaws.com/prod/commands/v2/ --region ap-southeast-1 -d '{"requestId": "2387421398054", "action":"sendcommand","deviceId":"77d4bbe4ce7dac52","type":"SSP","command":"REBBOT_SYSTEM","args":{}}'