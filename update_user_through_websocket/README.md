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
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "setChatUserAvailability","userId": "flavio-customer","storeId": "111","userType": "client","status": "AVAILABLE"}

join chat
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "joinChatSession","userId": "flavio-customer","storeId": "123456","userType": "client"}

initiate conversation
{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "initiateConversation","userId": "flavio-customer","userName": "Flavio","storeId": "ff4864da-f8a9-4542-ac6c-88b67412fb9f"}

send message
{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "sendChatMessage","userId": "flavio-customer","conversationId": "99e17f04-4e94-4b8b-ba21-ba8fa2f0d8c4","messageBody": "Do you get the message?"}

another customer
join chat
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "joinChatSession","userId": "flavio-customer-2","storeId": "111","userType": "client"}

initiate conversation
{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "initiateConversation","userId": "flavio-customer-2","userName": "Flavio","storeId": "111"}

send message
{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "sendChatMessage","userId": "flavio-customer-2","conversationId": "022ae56a-2404-4c77-b591-5bfdefd039a4","messageBody": "Do you get it?"}


{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "joinChatSession","userId": "flavio-customer","storeId": "ff4864da-f8a9-4542-ac6c-88b67412fb9f","userType": "client"}

agent scenario

wscat -c  wss://p77p1t3fnk.execute-api.ap-southeast-1.amazonaws.com/prod

joinSession
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "joinChatSession","userId": "ap-southeast-1:8b2b41f9-c2b7-45e5-8e8d-a323d6877e3d","storeId": "123456","userType": "agent"}

set availability agent 1
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "setChatUserAvailability","userId": "ap-southeast-1:8b2b41f9-c2b7-45e5-8e8d-a323d6877e3d","storeId": "ff4864da-f8a9-4542-ac6c-88b67412fb9f","userType": "agent","status": "AVAILABLE"}
subscribeToConversation
{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "subscribeToConversation","userId": "ap-southeast-1:8b2b41f9-c2b7-45e5-8e8d-a323d6877e3d","conversationId": "363887f4-f2ff-4e4f-8ff7-83cc1df59244"}

set availability agent 2
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "setChatUserAvailability","userId": "flavio-agent-2","storeId": "123456","userType": "agent","status": "AVAILABLE"}

set agent 2 as unavailable
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "setChatUserAvailability","userId": "flavio-agent-2","storeId": "123456","userType": "agent","status": "AVAILABLE"}

{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "joinChatSession","userId": "flavio-agent-2","storeId": "123456","userType": "agent"}


set agent 3 as available
{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "setChatUserAvailability","userId": "flavio-agent-3","storeId": "111","userType": "agent","status": "AVAILABLE"}

{"requestId": "4958fef9-8acf-4c53-8183-101a0747fe68","action": "joinChatSession","userId": "flavio-agent-3","storeId": "111","userType": "agent"}

subscribeToConversation
{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "subscribeToConversation","userId": "flavio-agent-3","conversationId": "022ae56a-2404-4c77-b591-5bfdefd039a4"}


send message
{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "sendChatMessage","userId": "ap-southeast-1:8b2b41f9-c2b7-45e5-8e8d-a323d6877e3d","conversationId": "363887f4-f2ff-4e4f-8ff7-83cc1df59244","messageBody": "Check this message?"}




{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "fetchUserById","userId": "ap-southeast-1:35ae723b-c36d-4986-94b6-20c1debcfeb0"}

{"requestId": "f656d039-0ed5-4dee-ac52-f8460653bab5","action": "updateUser","user": {"id":"abcd132542652","alias":"","email":"","enabled":0,"first_name":"FIRST_NAME","last_name":"","full_name":"","user_name":"","searchText":"SEARCH_TEXT","statusText":"","rating":0,"gender":"","mobilePhoneCountryCode":"","mobileNumber":"","userType":"web","entitlements":[],"createdAt":"2021-07-10T12:09:33.248172054+00:00","modifiedAt":""}}


checked users:
ap-southeast-1:32848a58-254c-411e-a6e6-c0fd0d20d4ff
ap-southeast-1:90103e71-9d63-4324-af3e-b3c32f5a997e
ap-southeast-1:01d28312-4346-4fa3-9a6b-15df91a34158