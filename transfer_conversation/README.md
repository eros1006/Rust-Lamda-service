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



{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "sendChatMessage","userId": "2563764312","conversationId": "2378492830238","messageBody": "Hello  Universe"}

{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "sendChatMessage","userId": "2563764312","conversationId": "7163f915-8e68-468c-a68e-21fdb9400f55","messageBody": "Hello  Universe"}


customer scenario

wscat -c  wss://p77p1t3fnk.execute-api.ap-southeast-1.amazonaws.com/prod

set availability
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "setChatUserAvailability","userId": "flavio-customer","storeId": "123456","userType": "customer","status": "AVAILABLE"}

initiate conversation
{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "initiateConversation","userId": "flavio-customer","userName": "Flavio","storeId": "123456"}

send message
{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "sendChatMessage","userId": "flavio-customer","conversationId": "437fbb52-92c1-4cc0-bfbe-761074eef10c","messageBody": "Hello Goodbye"}



agent scenario

wscat -c  wss://p77p1t3fnk.execute-api.ap-southeast-1.amazonaws.com/prod

set availability agent 1
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "setChatUserAvailability","userId": "flavio-agent","storeId": "123456","userType": "agent","status": "AVAILABLE"}
set availability agent 2
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "setChatUserAvailability","userId": "flavio-agent-2","storeId": "123456","userType": "agent","status": "AVAILABLE"}

subscribeToConversation
{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "subscribeToConversation","userId": "flavio-agent-2","conversationId": "437fbb52-92c1-4cc0-bfbe-761074eef10c"}