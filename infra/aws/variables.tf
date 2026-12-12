variable "project_name" {
  type    = string
  default = "cse415-app"
}

variable "aws_region" {
  type    = string
  default = "eu-central-1"
}

variable "azure_backend_url" {
  description = "Azure Container App URL"
  type        = string
  default     = "https://ca-cse415app-api.kindocean-dafaa4b3.swedencentral.azurecontainerapps.io"
}
