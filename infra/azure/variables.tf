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
  default     = "westeurope"
}
