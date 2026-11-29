# The public demos' server

This folder is the whole server for the four healthcare demos; it lives in this repository because Lab Report Assistant is the first of them.

Four healthcare demos, each with made-up patients, on one Linode 8 GB server, published through a Cloudflare Tunnel:

| Address | Demo | Internal address (for the tunnel) |
|---|---|---|
| https://lab-reports.johnmark.tech | Lab Report Assistant | `http://lab-reports:3000` |
| https://care-messages.johnmark.tech | Care Message Assistant | `http://care-messages:3000` |
| https://reminders.johnmark.tech | Care Reminders | `http://reminders:3000` |
| https://audit.johnmark.tech | Record Access Audit | `http://audit:3000` |

Nothing on the server is open to the internet except SSH: the tunnel connects out to Cloudflare. The demos' images are built by GitHub Actions in each repository and only downloaded here, so the server never compiles anything. Every email the demos write stays in a mail catcher on the server.

## What you need first

1. **A Linode 8 GB** (Shared CPU, Ubuntu 24.04 LTS, region Newark or Atlanta). Add your SSH key when creating it.
2. **An Anthropic API key just for the demos**, made in the Anthropic Console, with a **monthly spending limit** (for example US$20). This is the hard stop on cost; each demo also caps its own live AI calls per day.
3. **A Cloudflare Tunnel**: Cloudflare dashboard → Zero Trust → Networks → Tunnels → Create a tunnel → Cloudflared → name it `johnmark-demos` → copy the token shown for Docker. Keep it private.
4. **Nothing to do on GitHub**: each repository's `Image` workflow publishes its demo image to GitHub's registry, public like the repository, so the server pulls them without logging in.

## Set up the server (about 15 minutes)

Log in: `ssh root@<the server's IP>`.

```sh
# Updates, Docker, and a firewall that allows only SSH
apt-get update && apt-get -y upgrade
curl -fsSL https://get.docker.com | sh
ufw allow OpenSSH && ufw --force enable

# 2 GB of swap as a safety net
fallocate -l 2G /swapfile && chmod 600 /swapfile && mkswap /swapfile && swapon /swapfile
echo '/swapfile none swap sw 0 0' >> /etc/fstab

# This folder
mkdir -p /opt/demos && cd /opt/demos
```

Get this folder's files onto the server:

```sh
cd /opt/demos
for f in compose.yml postgres-init.sh .env.example; do
  curl -fsSLO https://raw.githubusercontent.com/Enriquez-Johnmark/lab-report-assistant/main/deploy/server/$f
done
chmod +x postgres-init.sh
```

Then:

```sh
cd /opt/demos
cp .env.example .env && chmod 600 .env
nano .env        # paste the API key and tunnel token; make each password and key with the commands in the file
docker compose up -d
docker compose ps
```

If a download stops with "429 Too Many Requests", Docker Hub is limiting downloads from that address for a while; wait a few minutes and run `docker compose up -d` again.

The first start takes a few minutes: each demo waits for its FHIR server, loads its made-up clinic, and makes its first demo.

## Connect the addresses (Cloudflare)

In your tunnel → Public Hostname → Add a public hostname, four times:

| Subdomain | Domain | Type | URL |
|---|---|---|---|
| lab-reports | johnmark.tech | HTTP | `lab-reports:3000` |
| care-messages | johnmark.tech | HTTP | `care-messages:3000` |
| reminders | johnmark.tech | HTTP | `reminders:3000` |
| audit | johnmark.tech | HTTP | `audit:3000` |

Cloudflare makes the DNS records itself. johnmark.tech itself (the portfolio) is not touched.

## Check it

Open each address on your phone and in a private browser window. Each shows how to try it; on Lab Report Assistant's login page, choose a demo account (it fills in the email and password), then "Log in", and the pages after it show "Demo: made-up patients…". Try Reset demo once.

## Everyday commands

```sh
cd /opt/demos
docker compose ps                     # what is running
docker compose logs -f lab-reports-app   # one demo's log
docker compose pull && docker compose up -d   # update to the newest images
docker compose restart care-messages-app      # restart one demo
```

In a rehearsal with all four demos, the whole server used about 4 GB of the 8 GB. Each demo resets itself every night and on its Reset demo button; nothing on the server needs backing up, because all data is made up and rebuilt on reset.
