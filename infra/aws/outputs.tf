output "s3_bucket_name" {
  value = aws_s3_bucket.uploads.bucket
}

output "lambda_function_name" {
  value = aws_lambda_function.file_processor.function_name
}

output "webhook_secret_arn" {
  value = aws_secretsmanager_secret.webhook_secret.arn
}

output "s3_uploader_iam_user" {
  value = aws_iam_user.s3_uploader.name
}
