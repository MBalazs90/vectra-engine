#!/bin/bash
set -euo pipefail

# ── One-time AWS infrastructure setup for ECS Fargate ──
# Run this once to create the cluster, log group, SSM parameters, and EFS.
# After this, use deploy.sh to push updates.

AWS_REGION="${AWS_REGION:-eu-west-1}"
CLUSTER_NAME="${CLUSTER_NAME:-ecs-prod-01}"
VPC_ID="${VPC_ID:?Set VPC_ID}"
SUBNET_IDS="${SUBNET_IDS:?Set SUBNET_IDS (comma-separated)}"
EFS_SG="${EFS_SG:-}"

echo "=== Setting up ECS Fargate infrastructure ==="

# ── 1. ECS Cluster ──
echo "→ Creating ECS cluster..."
aws ecs create-cluster --cluster-name "$CLUSTER_NAME" --region "$AWS_REGION" 2>/dev/null || true

# ── 2. CloudWatch log group ──
echo "→ Creating log group..."
aws logs create-log-group --log-group-name "/ecs/blog-engine" --region "$AWS_REGION" 2>/dev/null || true

# ── 3. SSM Parameters (secrets) ──
echo "→ Creating SSM parameters (fill these in AWS Console or CLI)..."
for param in SESSION_SECRET GRAPHQL_SECRET ADMIN_SECRET OPENAI_API_KEY; do
  aws ssm put-parameter \
    --name "/blog/${param}" \
    --type "SecureString" \
    --value "CHANGE_ME" \
    --overwrite \
    --region "$AWS_REGION" 2>/dev/null || true
  echo "  /blog/${param} → created (update value in AWS Console)"
done

# ── 4. EFS for persistent storage ──
echo "→ Creating EFS filesystem..."
EFS_ID=$(aws efs create-file-system \
  --performance-mode generalPurpose \
  --throughput-mode bursting \
  --encrypted \
  --tags Key=Name,Value=blog-engine-data \
  --region "$AWS_REGION" \
  --query "FileSystemId" --output text 2>/dev/null || \
  aws efs describe-file-systems --region "$AWS_REGION" \
    --query "FileSystems[?Name=='blog-engine-data'].FileSystemId" --output text)
echo "  EFS ID: ${EFS_ID}"

# Create mount targets in each subnet
IFS=',' read -ra SUBNETS <<< "$SUBNET_IDS"
for subnet in "${SUBNETS[@]}"; do
  echo "  Adding mount target in subnet ${subnet}..."
  aws efs create-mount-target \
    --file-system-id "$EFS_ID" \
    --subnet-id "$subnet" \
    --region "$AWS_REGION" 2>/dev/null || true
done

echo ""
echo "=== Setup complete ==="
echo ""
echo "Next steps:"
echo "1. Update SSM parameters with real values:"
echo "   aws ssm put-parameter --name /blog/SESSION_SECRET --type SecureString --value 'your-secret' --overwrite"
echo "   aws ssm put-parameter --name /blog/GRAPHQL_SECRET --type SecureString --value 'your-secret' --overwrite"
echo "   aws ssm put-parameter --name /blog/ADMIN_SECRET --type SecureString --value 'your-secret' --overwrite"
echo "   aws ssm put-parameter --name /blog/OPENAI_API_KEY --type SecureString --value 'sk-...' --overwrite"
echo ""
echo "2. Update deploy/aws/task-definition.json:"
echo "   Replace \${AWS_ACCOUNT_ID} with: $(aws sts get-caller-identity --query Account --output text)"
echo "   Replace \${AWS_REGION} with: ${AWS_REGION}"
echo "   Replace \${EFS_FILE_SYSTEM_ID} with: ${EFS_ID}"
echo ""
echo "3. Register the task definition:"
echo "   aws ecs register-task-definition --cli-input-json file://deploy/aws/task-definition.json"
echo ""
echo "4. Create an ALB and ECS service (or use deploy.sh after manual creation)"
