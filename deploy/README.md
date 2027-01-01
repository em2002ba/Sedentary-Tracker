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
5. Points the fixed live link (GitHub Pages, below) at the new deployment.
6. Keeps the demo online (20 minutes after a push, 30 minutes or your choice for a manual run),
   then shuts everything down cleanly. A newer deployment does not cancel the running one, so
   the old version stays online until the new one is live.

There is no Arduino in the cloud, so the deployment sets `SENSOR_MODE=simulate`: the server
generates realistic sensor data (active, fidgeting, sitting still) so the dashboard moves live.
With a real Arduino, leave `SENSOR_MODE` unset.

## Live demo for a presentation: push a change and watch it go live

The quick tunnel gets a new random address on every run, so the pipeline also keeps one
**fixed live link** on GitHub Pages: `https://em2002ba.github.io/Sedentary-Tracker/`.
It shows the live dashboard, says which commit is running, and switches to a newer
deployment by itself (within about a minute) with a "New version deployed" message.
The dashboard header also shows the running version (`Version abc1234 · deployed 12:05`).

One-time setup, after the first deployment has created the `gh-pages` branch:
GitHub > **Settings** > **Pages** > Source **Deploy from a branch** > `gh-pages`, folder `/ (root)` > **Save**.

In the presentation:

1. About 15 minutes before: **Actions** > **CI/CD Pipeline** > **Run workflow** (branch `main`, 60 minutes).
   The fixed live link now shows version 1.
2. During the talk: make a small visible change, e.g. the title in `frontend/index.html`,
   commit and `git push` to `main`.
3. Show the new run in **Actions**: Lint > Build & Test + Security scan > Docker > Deploy (about 4 minutes).
4. On the fixed live link the new version appears by itself, with the new commit in the header.

## Run it on your own computer

```bash
docker compose -f deploy/docker-compose.yml up -d     # uses APP_IMAGE, default sedentary-tracker:local
APP_IMAGE=ghcr.io/em2002ba/sedentary-tracker:latest docker compose -f deploy/docker-compose.yml up -d
deploy/smoke-test.sh                                   # checks http://localhost:8000
```
