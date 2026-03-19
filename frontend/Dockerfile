FROM node:22-bookworm-slim AS builder
WORKDIR /build
COPY package*.json ./
RUN npm ci
COPY . .
ARG PUBLIC_BACKEND_URL=http://backend:3000
ARG GRAPHQL_SECRET=""
ARG ADMIN_SECRET=""
ENV PUBLIC_BACKEND_URL=${PUBLIC_BACKEND_URL}
ENV GRAPHQL_SECRET=${GRAPHQL_SECRET}
ENV ADMIN_SECRET=${ADMIN_SECRET}
RUN npx astro build

FROM node:22-bookworm-slim
WORKDIR /app
COPY --from=builder /build/dist ./dist
COPY --from=builder /build/node_modules ./node_modules
COPY --from=builder /build/package.json ./
EXPOSE 4321
ENV HOST=0.0.0.0
ENV PORT=4321
CMD ["node", "dist/server/entry.mjs"]
