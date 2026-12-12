variable "project_name" {
  type    = string
  default = "cse415-app"
}

variable "aws_region" {
  type    = string
  default = "eu-central-1"
}

variable "azure_backend_url" {
  description = "Azure Container App URL (Azure deploy edildikten sonra güncellenir)"
  type        = string
  default     = "https://placeholder.azurecontainerapps.io"
}
