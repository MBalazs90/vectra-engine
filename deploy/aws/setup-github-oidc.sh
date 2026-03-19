#!/bin/bash
set -euo pipefail

# ── Setup GitHub Actions OIDC → AWS for MBalazs90/vectra-engine ──
# Run this once from your local machine with AWS admin credentials.

AWS_REGION="eu-west-1"
ACCOUNT_ID="983686533151"
ROLE_NAME="github-actions-vectra"
POLICY_NAME="github-actions-vectra-ecr"
SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"

echo "=== Setting up GitHub OIDC for AWS ==="

# 1. Create OIDC provider (idempotent — fails silently if exists)
echo "→ Creating OIDC identity provider..."
aws iam create-open-id-connect-provider \
  --url https://token.actions.githubusercontent.com \
  --client-id-list sts.amazonaws.com \
  --thumbprint-list 6938fd4d98bab03faadb97b34396831e3780aea1 \
  --region "$AWS_REGION" 2>/dev/null || echo "  (already exists)"

# 2. Create IAM role with trust policy
echo "→ Creating IAM role: ${ROLE_NAME}..."
aws iam create-role \
  --role-name "$ROLE_NAME" \
  --assume-role-policy-document "file://${SCRIPT_DIR}/github-oidc-trust-policy.json" \
  --description "GitHub Actions OIDC role for vectra-engine CI/CD" \
  2>/dev/null || echo "  (already exists — updating trust policy)"

# Update trust policy in case role already exists
aws iam update-assume-role-policy \
  --role-name "$ROLE_NAME" \
  --policy-document "file://${SCRIPT_DIR}/github-oidc-trust-policy.json"

# 3. Create and attach ECR push policy
echo "→ Attaching ECR push policy..."
POLICY_ARN="arn:aws:iam::${ACCOUNT_ID}:policy/${POLICY_NAME}"

aws iam create-policy \
  --policy-name "$POLICY_NAME" \
  --policy-document "file://${SCRIPT_DIR}/github-ecr-policy.json" \
  2>/dev/null || echo "  (policy already exists — updating)"

# Update policy if it already exists
POLICY_VERSION=$(aws iam list-policy-versions --policy-arn "$POLICY_ARN" --query "Versions[?!IsDefaultVersion].VersionId" --output text 2>/dev/null | head -1)
if [ -n "$POLICY_VERSION" ]; then
  aws iam delete-policy-version --policy-arn "$POLICY_ARN" --version-id "$POLICY_VERSION" 2>/dev/null || true
fi
aws iam create-policy-version \
  --policy-arn "$POLICY_ARN" \
  --policy-document "file://${SCRIPT_DIR}/github-ecr-policy.json" \
  --set-as-default 2>/dev/null || true

aws iam attach-role-policy \
  --role-name "$ROLE_NAME" \
  --policy-arn "$POLICY_ARN"

ROLE_ARN="arn:aws:iam::${ACCOUNT_ID}:role/${ROLE_NAME}"

echo ""
echo "=== Done ==="
echo ""
echo "Add this secret to your GitHub repo:"
echo "  Repo: https://github.com/MBalazs90/vectra-engine/settings/secrets/actions"
echo "  Name: AWS_ROLE_ARN"
echo "  Value: ${ROLE_ARN}"
