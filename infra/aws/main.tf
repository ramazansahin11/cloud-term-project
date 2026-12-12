data "aws_caller_identity" "current" {}

# 1. Private S3 Bucket (Object Storage)
resource "aws_s3_bucket" "uploads" {
  bucket        = "${var.project_name}-uploads-${data.aws_caller_identity.current.account_id}"
  force_destroy = true # terraform destroy sırasında dolu olsa bile temizler
}

resource "aws_s3_bucket_public_access_block" "uploads" {
  bucket                  = aws_s3_bucket.uploads.id
  block_public_acls       = true
  block_public_policy     = true
  ignore_public_acls      = true
  restrict_public_buckets = true
}

resource "aws_s3_bucket_cors_configuration" "uploads" {
  bucket = aws_s3_bucket.uploads.id
  cors_rule {
    allowed_headers = ["*"]
    allowed_methods = ["PUT", "POST", "GET"]
    allowed_origins = ["https://gentle-sea-0034da70f.4.azurestaticapps.net", "http://localhost:5173"]
    max_age_seconds = 3000
  }
}

# 2. AWS Secrets Manager (Azure Webhook gizli anahtarı)
resource "aws_secretsmanager_secret" "webhook_secret" {
  name                    = "${var.project_name}/webhook-secret"
  recovery_window_in_days = 0 # destroy sonrası hemen silinmesi için
}

resource "aws_secretsmanager_secret_version" "webhook_secret_val" {
  secret_id     = aws_secretsmanager_secret.webhook_secret.id
  secret_string = jsonencode({ webhook_secret = "change-me-after-deploy" })

  lifecycle {
    ignore_changes = [secret_string]
  }
}

# 2b. Azure Backend için en az yetkili S3 Uploader IAM kullanıcısı (sadece uploads/* PutObject)
resource "aws_iam_user" "s3_uploader" {
  name = "${var.project_name}-s3-uploader"
}

resource "aws_iam_user_policy" "s3_uploader_put" {
  name = "${var.project_name}-s3-uploader-put"
  user = aws_iam_user.s3_uploader.name
  policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Effect   = "Allow"
        Action   = ["s3:PutObject"]
        Resource = "${aws_s3_bucket.uploads.arn}/uploads/*"
      }
    ]
  })
}

# 3. Lambda IAM Role ve Yetkiler
resource "aws_iam_role" "lambda_role" {
  name = "${var.project_name}-lambda-role"
  assume_role_policy = jsonencode({
    Version = "2012-10-17"
    Statement = [{
      Action    = "sts:AssumeRole"
      Effect    = "Allow"
      Principal = { Service = "lambda.amazonaws.com" }
    }]
  })
}

resource "aws_iam_role_policy_attachment" "lambda_logs" {
  role       = aws_iam_role.lambda_role.name
  policy_arn = "arn:aws:iam::aws:policy/service-role/AWSLambdaBasicExecutionRole"
}

resource "aws_iam_role_policy" "lambda_s3_secrets" {
  name = "${var.project_name}-lambda-policy"
  role = aws_iam_role.lambda_role.id
  policy = jsonencode({
    Version = "2012-10-17"
    Statement = [
      {
        Effect   = "Allow"
        Action   = ["s3:GetObject"]
        Resource = "${aws_s3_bucket.uploads.arn}/*"
      },
      {
        Effect   = "Allow"
        Action   = ["secretsmanager:GetSecretValue"]
        Resource = aws_secretsmanager_secret.webhook_secret.arn
      }
    ]
  })
}

# 4. Lambda Fonksiyonu ve S3 Event Tetikleyicisi
data "archive_file" "lambda_zip" {
  type        = "zip"
  source_file = "${path.module}/../../lambda/handler.py"
  output_path = "${path.module}/lambda_payload.zip"
}

resource "aws_lambda_function" "file_processor" {
  filename         = data.archive_file.lambda_zip.output_path
  source_code_hash = data.archive_file.lambda_zip.output_base64sha256
  function_name    = "${var.project_name}-file-processor"
  role             = aws_iam_role.lambda_role.arn
  handler          = "handler.lambda_handler"
  runtime          = "python3.12"
  timeout          = 15

  environment {
    variables = {
      AZURE_BACKEND_URL = var.azure_backend_url
      SECRET_ARN        = aws_secretsmanager_secret.webhook_secret.arn
    }
  }
}

resource "aws_lambda_permission" "allow_s3" {
  statement_id  = "AllowExecutionFromS3"
  action        = "lambda:InvokeFunction"
  function_name = aws_lambda_function.file_processor.function_name
  principal     = "s3.amazonaws.com"
  source_arn    = aws_s3_bucket.uploads.arn
}

resource "aws_s3_bucket_notification" "bucket_notification" {
  bucket = aws_s3_bucket.uploads.id
  lambda_function {
    lambda_function_arn = aws_lambda_function.file_processor.arn
    events              = ["s3:ObjectCreated:*"]
  }
  depends_on = [aws_lambda_permission.allow_s3]
}
