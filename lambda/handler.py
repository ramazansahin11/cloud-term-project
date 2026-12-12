import json
import os

def lambda_handler(event, context):
    print("S3 Event received:", json.dumps(event))
    return {"statusCode": 200, "body": "Processed"}
