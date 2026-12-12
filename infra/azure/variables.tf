variable "project_name" {
  type    = string
  default = "cse415app"
}

variable "location" {
  type    = string
  default = "swedencentral"
}

variable "swa_location" {
  description = "Static Web Apps sadece belirli bölgeleri destekler"
  type        = string
  default     = "eastus2"
}

variable "aws_region" {
  description = "AWS S3 bucket bölgesi"
  type        = string
  default     = "eu-central-1"
}

variable "s3_bucket_name" {
  description = "AWS S3 upload bucket adı"
  type        = string
  default     = "cse415-app-uploads-401448503003"
}

variable "entra_client_id" {
  description = "Microsoft Entra ID SPA App Registration Client ID (cse415-survey-app)"
  type        = string
  default     = "6000cfd7-0f95-4c9c-b7c4-aeffa143b0a8"
}
