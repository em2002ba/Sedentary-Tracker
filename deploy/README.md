# Deployment

Deployment is fully automated by the `deploy` stage of `.github/workflows/ci-cd.yml`.
Every push to `main` (or a manual **Run workflow** in the Actions tab) does this with no manual steps:

1. Publishes the tested Docker image to GitHub Container Registry (`ghcr.io/em2002ba/sedentary-tracker`).
2. Starts the whole system from `deploy/docker-compose.yml`: the app (pulled from the registry),
   PostgreSQL and Redis. The database tables are created automatically from `migrations/`.
3. Runs `deploy/smoke-test.sh` against the running system: health check, dashboard,
   live sensor stream (WebSocket) and the FHIR API.
4. Publishes the deployment on a public HTTPS link (Cloudflare quick tunnel, no account needed),
   tests that link too, and shows it in the run summary and as **View deployment** on the
   `staging` environment.
5. Keeps the demo online (10 minutes after a push, 30 minutes or your choice for a manual run),
   then shuts everything down cleanly.

There is no Arduino in the cloud, so the deployment sets `SENSOR_MODE=simulate`: the server
generates realistic sensor data (active, fidgeting, sitting still) so the dashboard moves live.
With a real Arduino, leave `SENSOR_MODE` unset.

## Live demo for a presentation

GitHub > **Actions** > **CI/CD Pipeline** > **Run workflow** (branch `main`, enter minutes, e.g. 60).
When the run reaches **Deploy to staging**, open the link from the run summary.

## Run it on your own computer

```bash
docker compose -f deploy/docker-compose.yml up -d     # uses APP_IMAGE, default sedentary-tracker:local
APP_IMAGE=ghcr.io/em2002ba/sedentary-tracker:latest docker compose -f deploy/docker-compose.yml up -d
deploy/smoke-test.sh                                   # checks http://localhost:8000
```
