terraform {
  required_version = ">= 1.10.0"
  required_providers {
    azurerm = {
      source  = "hashicorp/azurerm"
      version = "~> 4.0"
    }
  }

  backend "azurerm" {
    resource_group_name  = "rg-cse415-tfstate"
    storage_account_name = "cse415tfstateramazan26"
    container_name       = "tfstate"
    key                  = "project/prod.tfstate"
    use_azuread_auth     = true
  }
}

provider "azurerm" {
  features {}
}
