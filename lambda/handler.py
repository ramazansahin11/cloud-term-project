import json
import os
import urllib.parse
import urllib.request
import urllib.error
import boto3

s3 = boto3.client("s3")
secrets_client = boto3.client("secretsmanager")

SECRET_ARN = os.environ.get("SECRET_ARN", "")
RAW_URL = os.environ.get("AZURE_BACKEND_URL", "").strip().rstrip("/")
AZURE_BACKEND_URL = (
    RAW_URL if RAW_URL.startswith("http") else f"https://{RAW_URL}"
) if RAW_URL else ""


def get_webhook_secret() -> str:
    if not SECRET_ARN:
        raise ValueError("SECRET_ARN ortam değişkeni tanımlı değil.")
    resp = secrets_client.get_secret_value(SecretId=SECRET_ARN)
    secret_str = resp.get("SecretString", "")
    try:
        parsed = json.loads(secret_str)
        if isinstance(parsed, dict):
            return parsed.get("webhook_secret") or next(iter(parsed.values()))
    except json.JSONDecodeError:
        pass
    return secret_str.strip()


def lambda_handler(event, context):
    if not AZURE_BACKEND_URL:
        raise ValueError("AZURE_BACKEND_URL ortam değişkeni tanımlı değil.")

    webhook_secret = get_webhook_secret()
    endpoint = f"{AZURE_BACKEND_URL}/api/internal/webhook/survey-import"

    processed = []

    for record in event.get("Records", []):
        bucket = record["s3"]["bucket"]["name"]
        key = urllib.parse.unquote_plus(record["s3"]["object"]["key"])

        if not key.endswith(".json"):
            print(f"Atlandı (JSON değil): {key}")
            continue

        obj = s3.get_object(Bucket=bucket, Key=key)
        raw_body = obj["Body"].read().decode("utf-8")

        survey_payload = json.loads(raw_body)
        if "title" not in survey_payload or "questions" not in survey_payload:
            raise ValueError(f"Geçersiz anket şeması ({key}): 'title' ve 'questions' zorunludur.")

        req = urllib.request.Request(
            endpoint,
            data=json.dumps(survey_payload).encode("utf-8"),
            headers={
                "Content-Type": "application/json",
                "x-webhook-secret": webhook_secret,
            },
            method="POST",
        )

        try:
            with urllib.request.urlopen(req, timeout=10) as response:
                resp_body = response.read().decode("utf-8")
                print(f"Başarılı ({key}) -> HTTP {response.status}: {resp_body}")
                processed.append({"key": key, "status": response.status})
        except urllib.error.HTTPError as e:
            err_body = e.read().decode("utf-8", errors="ignore")
            print(f"Azure Webhook hatası ({key}) -> HTTP {e.code}: {err_body}")
            raise

    return {
        "statusCode": 200,
        "body": json.dumps({"processed": processed}),
    }
