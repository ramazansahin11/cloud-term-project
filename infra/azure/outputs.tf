output "static_web_app_url" {
  value = "https://${azurerm_static_web_app.frontend.default_host_name}"
}

output "backend_api_url" {
  value = "https://${azurerm_container_app.backend.ingress[0].fqdn}"
}

output "cosmos_endpoint" {
  value = azurerm_cosmosdb_account.db.endpoint
}

output "key_vault_uri" {
  value = azurerm_key_vault.kv.vault_uri
}
