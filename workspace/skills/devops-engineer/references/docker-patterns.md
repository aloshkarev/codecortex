# Docker Best Practices

Containerization must prioritize security, minimal image size, and fast build times.

## 1. Multi-Stage Builds
Always use multi-stage builds to separate the build environment (which requires compilers and dev dependencies) from the runtime environment (which only needs the compiled binary/assets).

```dockerfile
# Stage 1: Build
FROM node:20-alpine AS builder
WORKDIR /app
COPY package*.json ./
RUN npm ci
COPY . .
RUN npm run build

# Stage 2: Production
FROM node:20-alpine AS runner
WORKDIR /app
COPY --from=builder /app/package*.json ./
COPY --from=builder /app/node_modules ./node_modules
COPY --from=builder /app/dist ./dist
CMD ["node", "dist/main.js"]
```

## 2. Run as Non-Root User
By default, Docker runs processes as root. This is a massive security risk. Always drop privileges.
```dockerfile
# Create a dedicated user
RUN addgroup -S appgroup && adduser -S appuser -G appgroup
USER appuser
```

## 3. Layer Caching & Instruction Ordering
Docker caches layers sequentially. If a layer changes, all subsequent layers are rebuilt.
- **DO NOT** `COPY . .` before installing dependencies.
- **DO** copy only `package.json`/`Cargo.toml`/`requirements.txt` first, install dependencies, and *then* copy the rest of the source code.

## 4. Use `.dockerignore`
A proper `.dockerignore` prevents accidental inclusion of local secrets (`.env`), local node_modules, and git history, dramatically reducing build context size.

## 5. Prefer Alpine or Distroless
Use minimal base images like `alpine` or Google's `distroless` images. They reduce the attack surface by excluding unnecessary shell utilities and package managers in production.