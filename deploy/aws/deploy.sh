#!/bin/bash
set -euo pipefail

# ── Configuration ──
AWS_REGION="${AWS_REGION:-eu-west-1}"
AWS_ACCOUNT_ID=$(aws sts get-caller-identity --query Account --output text)
ECR_BACKEND="${AWS_ACCOUNT_ID}.dkr.ecr.${AWS_REGION}.amazonaws.com/blog-backend"
ECR_FRONTEND="${AWS_ACCOUNT_ID}.dkr.ecr.${AWS_REGION}.amazonaws.com/blog-frontend"
CLUSTER_NAME="${CLUSTER_NAME:-ecs-prod-01}"
SERVICE_NAME="${SERVICE_NAME:-blog-engine}"

echo "=== Deploying blog-engine to ECS Fargate ==="
echo "Region: ${AWS_REGION}"
echo "Account: ${AWS_ACCOUNT_ID}"

# ── Step 1: Create ECR repositories (idempotent) ──
echo "→ Ensuring ECR repositories..."
aws ecr describe-repositories --repository-names blog-backend 2>/dev/null || \
  aws ecr create-repository --repository-name blog-backend --region "$AWS_REGION"
aws ecr describe-repositories --repository-names blog-frontend 2>/dev/null || \
  aws ecr create-repository --repository-name blog-frontend --region "$AWS_REGION"

# ── Step 2: Login to ECR ──
echo "→ Logging into ECR..."
aws ecr get-login-password --region "$AWS_REGION" | \
  docker login --username AWS --password-stdin "${AWS_ACCOUNT_ID}.dkr.ecr.${AWS_REGION}.amazonaws.com"

# ── Step 3: Build & push backend ──
echo "→ Building backend..."
docker build -t blog-backend ./backend
docker tag blog-backend:latest "${ECR_BACKEND}:latest"
docker push "${ECR_BACKEND}:latest"

# ── Step 4: Build & push frontend ──
echo "→ Building frontend..."
docker build -t blog-frontend ./frontend \
  --build-arg PUBLIC_BACKEND_URL=http://localhost:3000 \
  --build-arg GRAPHQL_SECRET="${GRAPHQL_SECRET:-}" \
  --build-arg ADMIN_SECRET="${ADMIN_SECRET:-}"
docker tag blog-frontend:latest "${ECR_FRONTEND}:latest"
docker push "${ECR_FRONTEND}:latest"

# ── Step 5: Update ECS service ──
echo "→ Updating ECS service..."
aws ecs update-service \
  --cluster "$CLUSTER_NAME" \
  --service "$SERVICE_NAME" \
  --force-new-deployment \
  --region "$AWS_REGION"

echo "=== Deploy complete. Service updating... ==="
echo "Monitor: aws ecs describe-services --cluster ${CLUSTER_NAME} --services ${SERVICE_NAME} --region ${AWS_REGION}"
