# CLOUD TERM PROJECT  
**Instructions**  
Build and deploy a small but complete web application on multi-cloud environment. The topic is free: a booking system, a photo gallery, a study planner, a small shop, anything with a real purpose. Keep the features modest; the grade is about the cloud architecture, not the size of the app.  
**Mandatory components**  

| Component | Requirement | Examples |
| ---------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------- |
| Multi-cloud | Use at least two providers (Azure, AWS or Google Cloud). Each provider must host at least one real component, and the two must talk to each other. | Front end and API on Azure, function and storage on AWS |
| Web interface | A browser front end that users interact with. | Azure Static Web Apps, S3 + CloudFront, Firebase Hosting |
| Backend | An API that the front end calls. | App Service, Container Apps, Cloud Run, Lambda behind API Gateway |
| Database | Persistent data used by the app. | Azure SQL (free offer), Cosmos DB free tier, Firestore, DynamoDB |
| Serverless function | At least one function triggered by an event, not only by HTTP (upload, queue message, timer). | Azure Functions, AWS Lambda, Cloud Run functions |
| Object storage | Files uploaded or produced by the app, in a private bucket or container. | S3, Azure Blob Storage, Cloud Storage |
| Secrets | No secrets in code, in the repository or in plain app settings. | Azure Key Vault, AWS Secrets Manager, Google Secret Manager |
| Authentication | Users sign in with Microsoft Entra ID; the backend validates the token. | Entra ID app registration, Entra External ID |
| Analytics | Google Analytics 4 on the front end, with at least one custom event. | gtag('event', 'upload_photo') |
| Infrastructure as code | All cloud resources on both providers are created with Terraform, with remote state. Anything created by hand must be listed and justified in the README. | infra/ folder, one stack per cloud |
| CI/CD | GitHub Actions: on pull requests run checks and terraform plan; on merge to main deploy. Cloud access through OIDC. | .github/workflows/ |
  
****Keep the cost low****  
* Use free tiers, free offers and student credits only. Most projects can run at **zero cost**; the whole project should stay under **USD 30**.  
* Prefer services that scale to zero (functions, serverless containers, static hosting).  
* Avoid expensive always-on resources: NAT gateways, managed Kubernetes clusters, large database instances, VMs left running.  
* Create a **budget alert** (for example USD 5) on every account before you build anything.  
* Run terraform destroy when you do not need the environment, and after your recording.  
**Deliverables**  
1. **GitHub repository** (public, or shared with the instructor) containing:  
    * the application code, the Terraform code and the workflows;  
    * a **README** with: an architecture diagram, which component runs on which cloud and why, how to deploy, the cost estimate and a screenshot of the actual cost, and each member’s contribution;  
    * no secrets anywhere in the history.  
2. **Demo video:** a screen recording of **at most 10 minutes**, linked in the README (YouTube unlisted, OneDrive or Google Drive). Suggested outline:  
    * 1 min: the idea and the architecture diagram;  
    * 4 min: the running app: Entra sign-in, a feature using the database, an upload that triggers the function, the custom event in the GA4 real-time view;  
    * 4 min: Terraform code, one pipeline run (plan on a pull request, deploy on merge), secrets in the vault;  
    * 1 min: costs and what you would improve.  
  
A missing mandatory component costs the points of its criterion. Projects that cannot be shown working in the video are graded on the repository only.  
