[![Rust](https://img.shields.io/badge/-Rust-black?style=flat&logo=rust&logoColor=D34516)](https://www.rust-lang.org/)
[![Cloudflare](https://img.shields.io/badge/-Cloudflare-black?style=flat&logo=cloudflare&logoColor=D34516)](https://pages.cloudflare.com/)

<div align="start">
  <img
    src="./.github/assets/rust-rewrite-birb.png"
    alt="Four-panel comic: an angry blue bird yells at a cracker labelled 'Rewrite in Rust', bites it, then falls in love with it"
    width="550"
    height="550"
    />
</div>

# Rusume

> A resume website written in Rust. JSON in, site out!

Rusume reads your experience from `candidate.json` and builds a small static site for Cloudflare Pages (This is just what I found to be the most efficient for myself but if you wanna host this in other places then you are definitely allowed to!)

There is no Javascript, and there is no server.

It has two versions of the same resume, because two kinds of people read it:

| Page | Address | Written for |
| --- | --- | --- |
| Home | `/` | Everyone. Two cards that lead to the resumes. |
| Technical detail | `/resume` | Engineers and hiring managers: full scope, stack and metrics. |
| Quick overview | `/resume/overview` | Recruiters: plain English, readable in about 20 seconds. |

## Table of Contents

- [Rusume](#rusume)
  - [Table of Contents](#table-of-contents)
  - [Getting Started](#getting-started)
  - [Writing Your "Rusume"](#writing-your-rusume)
  - [Commands](#commands)
  - [Project Structure](#project-structure)
  - [Deploying](#deploying)
  - [Contact](#contact)

## Getting Started

You need [Rust](https://rustup.rs) 1.85 or newer. The `make` commands also need Bash, so on Windows run them from Git Bash. Deploying needs [Node.js](https://nodejs.org).

1. Clone the repository:

```bash
git clone https://github.com/Hi-kue/rusume.git
cd rusume
```

1. Create your own `candidate.json` from the template, then replace the example content with yours:

```bash
cp candidate.jsonc candidate.json
```

1. Build the site into `dist/`:

```bash
cargo run
```

## Writing Your "Rusume"

Everything on the site comes from `candidate.json`, so you can update your resume without touching any Rust. The comments in [`candidate.jsonc`](./candidate.jsonc) explain each field. You can keep `//` comments in your own file too.

Each job has two lists of bullets, one for each resume:

```jsonc
{
    "company": "Acme",
    "title": "Software Engineer",
    "start": "2026-05",
    "end": "present",
    "location": "Remote",
    "technical": ["Cut response time by **20%** by caching **PostgreSQL** queries in **Redis**."],
    "nonTechnical": ["Built a booking app with **React** so customers could reserve a table without calling."]
}
```

- **Bold text:** put `**` on both sides of a word.
- **Hide a job from one page:** set that page's list to `[]`.
- **Mistakes:** if a required field is missing or misspelled, the build stops, names the field, and gives the line where that section ends. `internship` is optional, so a typo there is ignored. Check the dates on the page.

> [!IMPORTANT]
> `candidate.json` is ignored by Git, so it stays on your computer. The site never shows the `email` and `phone` fields. It shows `publicEmail`, your location and your links. Anything you write in a bullet is public.

## Commands

| Command | What it does |
| --- | --- |
| `make run` | Builds the site into `dist/`, without cleaning or checks. |
| `make test` | Runs the tests. |
| `make build` | Cleans, runs every check, then builds. |
| `make deploy` | Does everything `make build` does, then publishes to Cloudflare Pages. |
| `make clean` | Deletes `target/`, `dist/` and `.wrangler/`. |
| `make help` | Lists every command. |

## Project Structure

```
candidate.jsonc     Template for your candidate.json.
public/             CSS, fonts and images, served from the site root.
src/
  main.rs           Starting point: load, then write the site.
  io.rs             Reads candidate.json and writes dist/.
  types.rs          The structure candidate.json must have.
  pages.rs          The HTML for each page.
tests/              Tests and their example data.
scripts/            The scripts behind the make commands.
resume/             LaTeX version of the resume.
```

Files in `public/` keep their path without the `public` part: `public/css/styles.css` is served at `/css/styles.css`.

## Deploying

```bash
npx wrangler login
make deploy
```

Deploy from your own computer. Cloudflare can't build the site from GitHub, because `candidate.json` isn't in the repository.

The project name is set in [`wrangler.toml`](./wrangler.toml). Change it to your own before your first deploy.

## Contact

- Website: [hikue.dev](https://hikue.dev)
- Email: [contact@hikue.dev](mailto:contact@hikue.dev)
