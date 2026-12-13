# CSE 415 Multi-Cloud Survey Platform

A lightweight, serverless-first, multi-cloud survey creation, sharing, and real-time analytics platform built across **Microsoft Azure** and **Amazon Web Services (AWS)**.

> **Demo Video:** https://youtu.be/99TS9_Pw1eM

---

## 1. Architecture Diagram

```mermaid
flowchart LR
    User["User Browser\n(Admin / Respondent)"]

    subgraph Azure["Microsoft Azure (swedencentral & eastus2)"]
        SWA["Azure Static Web Apps\n(Frontend + MSAL.js + GA4)"]
        Entra["Microsoft Entra ID\n(OIDC / JWT Auth)"]
        ACA["Azure Container Apps\n(Rust Axum API, scale-to-zero)"]
        Cosmos["Azure Cosmos DB\n(Free Tier, NoSQL)"]
        KV["Azure Key Vault\n(RBAC + Managed Identity)"]
    end

    subgraph AWS["Amazon Web Services (eu-central-1)"]
        S3["Amazon S3\n(Private Uploads Bucket)"]
        Lambda["AWS Lambda\n(Python 3.12 File Processor)"]
        SM["AWS Secrets Manager\n(Webhook Secret)"]
    end

    GA4["Google Analytics 4\n(Custom Events)"]

    User -->|"HTTPS"| SWA
    User <-->|"Sign-in (PKCE / JWT)"| Entra
    SWA -->|"gtag custom events"| GA4
    SWA -->|"REST API + Bearer JWT"| ACA
    ACA -->|"JWKS signature check"| Entra
    ACA -->|"Read/Write Surveys & Votes"| Cosmos
    ACA -->|"Fetch Secrets (UAMI)"| KV
    ACA -->|"Generate Presigned PUT URL"| S3
    User -->|"Direct JSON Upload (PUT)"| S3
    S3 -->|"s3:ObjectCreated:*"| Lambda
    Lambda -->|"GetSecretValue"| SM
    Lambda -->|"POST /api/internal/webhook/survey-import\n(x-webhook-secret)"| ACA
```

---

## 2. Multi-Cloud Component Breakdown & Rationale

| Component | Cloud Provider | Service | Resource Name | Why This Cloud / Service |
|---|---|---|---|---|
| **Web Interface** | Azure | Static Web Apps (Free) | `swa-cse415app-ramazan` | Free tier with global CDN and HTTPS out of the box. |
| **Authentication** | Azure | Microsoft Entra ID | `cse415-survey-app` | Native Microsoft identity provider; frontend acquires JWT via MSAL.js and backend cryptographically validates RS256 signatures against Entra JWKS. |
| **Backend API** | Azure | Container Apps | `ca-cse415app-api` | Scales to zero (`min_replicas = 0`) when idle, avoiding always-on compute costs; runs a lightweight Rust/Axum binary. |
| **Database** | Azure | Cosmos DB (Free Tier) | `cosmos-cse415app-ramazan26` | 1000 RU/s and 25 GB free permanently; low-latency co-location with the API in `swedencentral`. |
| **Azure Secrets** | Azure | Key Vault (RBAC) | `kv-cse415app-rmz26` | Stores `cosmos-key`, `webhook-secret`, and AWS S3 uploader credentials; accessed via User-Assigned Managed Identity (zero plain app settings). |
| **Object Storage** | AWS | Amazon S3 (Private) | `cse415-app-uploads-401448503003` | Industry-standard private object storage with native presigned URL uploads and S3 event triggers. |
| **Serverless Function** | AWS | AWS Lambda (Python 3.12) | `cse415-app-file-processor` | Event-driven (`s3:ObjectCreated:*`); validates uploaded survey JSON files and pushes them across clouds to the Azure Container Apps webhook. |
| **AWS Secrets** | AWS | AWS Secrets Manager | `cse415-app/webhook-secret` | Securely stores the shared webhook secret read by Lambda at runtime via IAM role. |
| **Analytics** | Google | Google Analytics 4 | `frontend/index.html` | Tracks page views and custom events (`create_survey`, `upload_survey_json`, `submit_vote`). |
| **IaC & CI/CD** | GitHub | Terraform + GitHub Actions | `infra/azure`, `infra/aws`, `.github/workflows/` | Separate remote-state Terraform stacks per cloud; OIDC-based passwordless deployments on merge to `main` and validation/plan on PRs. |

---

## 3. Resources Created by Hand (and Justification)

All application cloud resources are provisioned via Terraform (`infra/azure` and `infra/aws`). Only bootstrap and external-identity prerequisites were created manually:

1. **Terraform Remote State Backends**
   - Azure Storage Account (`rg-cse415-tfstate` / `cse415tfstateramazan26`) and AWS S3 Bucket (`cse415-tfstate-ramazan-2026`).
   - *Justification:* Remote state storage must exist before `terraform init` can run (standard Terraform bootstrap requirement).
2. **CI/CD OIDC Trust Setup**
   - Azure Entra ID App Registration (`github-actions-cse415`) with Federated Identity Credentials for this GitHub repository, and AWS IAM OIDC Identity Provider + IAM Role (`AWS_ROLE_ARN`).
   - *Justification:* Required beforehand so GitHub Actions can authenticate to Azure and AWS via OIDC without long-lived secrets.
3. **Microsoft Entra ID SPA App Registration (`cse415-survey-app`)**
   - *Justification:* Configured once in Microsoft Entra ID with SPA redirect URIs (`https://gentle-sea-0034da70f.4.azurestaticapps.net` and `http://localhost:5173`) to issue OIDC JWTs validated by the Rust backend.
4. **Google Analytics 4 Property**
   - *Justification:* Created in Google Analytics console to obtain the GA4 Measurement ID.
5. **Account Budget Alerts ($5 USD)**
   - AWS Budget (`cse415-project-budget`, $5/month) and Azure Consumption Budget ($5/month).
   - *Justification:* Created at the account/subscription level before provisioning resources to prevent unexpected charges.
6. **Secret Values in Vaults**
   - The shared `webhook-secret` value and the AWS `cse415-app-s3-uploader` IAM Access Key are populated directly into AWS Secrets Manager and Azure Key Vault (with `lifecycle { ignore_changes }` in Terraform) so real secret values never appear in code or Git history.

---

## 4. How to Deploy

### Prerequisites
- Azure CLI (`az`), AWS CLI (`aws`), Terraform (`>= 1.10.0`), and a GitHub repository with OIDC configured.
- GitHub Repository Secrets (IDs/ARNs only, no static cloud passwords):
  - `AZURE_CLIENT_ID`, `AZURE_TENANT_ID`, `AZURE_SUBSCRIPTION_ID`
  - `AWS_ROLE_ARN`

### Deployment Steps
1. **Provision AWS Infrastructure:**
   ```bash
   cd infra/aws
   terraform init
   terraform apply
   ```
2. **Provision Azure Infrastructure:**
   ```bash
   cd infra/azure
   terraform init
   terraform apply
   ```
3. **Populate Vault Secrets (one-time):**
   - Generate a random `webhook-secret` and store it in both AWS Secrets Manager (`cse415-app/webhook-secret`) and Azure Key Vault (`webhook-secret`).
   - Create an access key for the Terraform-managed `cse415-app-s3-uploader` IAM user and store it in Azure Key Vault (`aws-access-key-id`, `aws-secret-access-key`).
4. **CI/CD Pipelines (`.github/workflows/`):**
   - **Pull Requests:** Runs `terraform fmt -check`, `terraform validate`, `terraform plan` (`infra.yml`), `cargo check` & `cargo test` (`deploy-backend.yml`), and frontend config validation (`deploy-frontend.yml`).
   - **Merge to `main`:** Automatically applies Terraform, builds & pushes the Rust Docker image to GHCR and updates Azure Container Apps via OIDC, and deploys the frontend to Azure Static Web Apps via OIDC.
5. **Tear Down (Cost Control):**
   ```bash
   terraform -chdir=infra/aws destroy
   terraform -chdir=infra/azure destroy
   ```

---

## 5. Cost Estimate & Actual Cost

| Service | Tier / Pricing Model | Estimated Monthly Cost |
|---|---|---|
| Azure Static Web Apps | Free Tier | $0.00 |
| Azure Cosmos DB | Free Tier (1000 RU/s, 25 GB) | $0.00 |
| Azure Container Apps | Consumption (scale to zero, 180k vCPU-s free) | $0.00 |
| Azure Key Vault | Standard ($0.03 / 10k operations) | < $0.05 |
| Azure Log Analytics | First 5 GB/month free | $0.00 |
| AWS S3 | Free Tier / minimal storage (< 1 MB) | < $0.01 |
| AWS Lambda | Always Free (1M requests/month) | $0.00 |
| AWS Secrets Manager | $0.40 / secret / month (prorated) | ~$0.40 |
| **Total Estimated Cost** | | **< $1.00 / month** |

### Actual Cost Screenshots

- **Azure Actual Cost (`< $0.01`):** Cosmos DB `$0.00`, Log Analytics `$0.00`, Key Vault `< $0.01`, Storage `< $0.01`.

  ![Azure Cost Management](docs/azure-cost.png)

- **AWS Actual Cost (`$0.02` month-to-date, `$0.06` forecasted):**

  ![AWS Billing Cost Breakdown](docs/aws-cost.png)

---

## 6. Team Contributions

- **Ramazan Şahin:** Multi-cloud architecture, Terraform IaC (Azure & AWS), Rust Axum backend with Entra ID JWT validation, Python AWS Lambda S3 processor, frontend SPA, and GitHub Actions OIDC CI/CD pipelines.
