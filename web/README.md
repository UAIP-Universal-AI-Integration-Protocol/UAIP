# UAIP Web

Marketing site and docs frontend for UAIP, built with Next.js App Router and shadcn/ui patterns.

## Stack

- Next.js + React + TypeScript
- Tailwind CSS
- shadcn/ui compatible structure (`components.json`, `src/components/ui`)

## Commands

```bash
npm install
npm run dev
```

## shadcn CLI

If you want to (re)generate components via CLI:

```bash
npx shadcn@latest init -d
npx shadcn@latest add button card badge separator
```

## Routes

- `/`: landing page
- `/docs`: documentation overview
- `/docs/getting-started`
- `/docs/api`
- `/docs/guides`
- `/docs/faq`
