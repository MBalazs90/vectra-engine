import * as pulumi from "@pulumi/pulumi";
import * as aws from "@pulumi/aws";

const config = new pulumi.Config();
const vpcId = config.require("vpcId");
const subnetIds = config.requireObject<string[]>("subnetIds");
const clusterArn = config.require("clusterArn");
const ecrRegistry = config.require("ecrRegistry");
const ecrRepository = config.require("ecrRepository");
const rpId = config.require("rpId");
const rpOrigin = config.require("rpOrigin");
const siteUrl = config.require("siteUrl");
const adminUsername = config.get("adminUsername") || "admin";
const cpu = config.get("cpu") || "512";
const memory = config.get("memory") || "1024";

// Secrets (set via: pulumi config set --secret sessionSecret xxx)
const sessionSecret = config.requireSecret("sessionSecret");
const graphqlSecret = config.getSecret("graphqlSecret") || pulumi.output("");
const adminSecret = config.getSecret("adminSecret") || pulumi.output("");
const openaiApiKey = config.getSecret("openaiApiKey") || pulumi.output("");
const pineconeApiKey = config.getSecret("pineconeApiKey") || pulumi.output("");
const pineconeIndexHost = config.get("pineconeIndexHost") || "";

// Image tags (overridden in CI via --config)
const backendTag = config.get("backendTag") || "latest";
const frontendTag = config.get("frontendTag") || "latest";

// ── Cloudflare IP ranges (https://www.cloudflare.com/ips/) ──
const cloudflareIpv4 = [
  "173.245.48.0/20", "103.21.244.0/22", "103.22.200.0/22", "103.31.4.0/22",
  "141.101.64.0/18", "108.162.192.0/18", "190.93.240.0/20", "188.114.96.0/20",
  "197.234.240.0/22", "198.41.128.0/17", "162.158.0.0/15", "104.16.0.0/13",
  "104.24.0.0/14", "172.64.0.0/13", "131.0.72.0/22",
];

// ── Security Group (Cloudflare + VPC for NLB health checks) ──
const sg = new aws.ec2.SecurityGroup("vectra-sg", {
  vpcId,
  description: "Vectra - allow traffic from Cloudflare and NLB health checks",
  ingress: [
    // NLB health checks come from within the VPC
    { protocol: "tcp", fromPort: 80, toPort: 80, cidrBlocks: ["10.0.0.0/16"] },
    // Cloudflare traffic (NLB preserves source IP)
    ...cloudflareIpv4.map(cidr => ({
      protocol: "tcp", fromPort: 80, toPort: 80, cidrBlocks: [cidr],
    })),
    ...cloudflareIpv4.map(cidr => ({
      protocol: "tcp", fromPort: 3000, toPort: 3000, cidrBlocks: [cidr],
    })),
  ],
  egress: [
    { protocol: "-1", fromPort: 0, toPort: 0, cidrBlocks: ["0.0.0.0/0"] },
  ],
});

// ── EFS (persistent storage for SQLite + uploads) ──
const efsSg = new aws.ec2.SecurityGroup("vectra-efs-sg", {
  vpcId,
  description: "Vectra EFS - allow NFS from task SG",
  ingress: [{
    protocol: "tcp", fromPort: 2049, toPort: 2049,
    securityGroups: [sg.id],
  }],
  egress: [
    { protocol: "-1", fromPort: 0, toPort: 0, cidrBlocks: ["0.0.0.0/0"] },
  ],
});

const efs = new aws.efs.FileSystem("vectra-efs", {
  encrypted: true,
  performanceMode: "generalPurpose",
  throughputMode: "bursting",
  tags: { Name: "vectra-data" },
});

const mountTargets = subnetIds.map((subnetId, i) =>
  new aws.efs.MountTarget(`vectra-efs-mt-${i}`, {
    fileSystemId: efs.id,
    subnetId,
    securityGroups: [efsSg.id],
  })
);

const efsAccessPoint = new aws.efs.AccessPoint("vectra-efs-ap", {
  fileSystemId: efs.id,
  posixUser: { uid: 0, gid: 0 },
  rootDirectory: {
    path: "/vectra-data",
    creationInfo: { ownerUid: 0, ownerGid: 0, permissions: "755" },
  },
});

// ── Elastic IP + NLB (static IP, zero-downtime deploys) ──
const eip = new aws.ec2.Eip("vectra-eip", {
  domain: "vpc",
  tags: { Name: "vectra" },
});

const nlb = new aws.lb.LoadBalancer("vectra-nlb", {
  loadBalancerType: "network",
  subnetMappings: subnetIds.map(subnetId => ({
    subnetId,
    allocationId: eip.allocationId,
  })),
  tags: { Name: "vectra" },
});

const targetGroup = new aws.lb.TargetGroup("vectra-tg", {
  port: 80,
  protocol: "TCP",
  targetType: "ip",
  vpcId,
  healthCheck: {
    protocol: "HTTP",
    path: "/health",
    port: "80",
    healthyThreshold: 2,
    unhealthyThreshold: 2,
    interval: 10,
  },
  deregistrationDelay: 30,
});

new aws.lb.Listener("vectra-listener", {
  loadBalancerArn: nlb.arn,
  port: 80,
  protocol: "TCP",
  defaultActions: [{
    type: "forward",
    targetGroupArn: targetGroup.arn,
  }],
});

// ── IAM Roles ──
const taskExecutionRole = new aws.iam.Role("vectra-task-execution-role", {
  assumeRolePolicy: JSON.stringify({
    Version: "2012-10-17",
    Statement: [{
      Effect: "Allow",
      Principal: { Service: "ecs-tasks.amazonaws.com" },
      Action: "sts:AssumeRole",
    }],
  }),
});

new aws.iam.RolePolicyAttachment("vectra-task-execution-policy", {
  role: taskExecutionRole.name,
  policyArn: "arn:aws:iam::aws:policy/service-role/AmazonECSTaskExecutionRolePolicy",
});

const taskRole = new aws.iam.Role("vectra-task-role", {
  assumeRolePolicy: JSON.stringify({
    Version: "2012-10-17",
    Statement: [{
      Effect: "Allow",
      Principal: { Service: "ecs-tasks.amazonaws.com" },
      Action: "sts:AssumeRole",
    }],
  }),
});

// ── Log Group ──
const logGroup = new aws.cloudwatch.LogGroup("vectra-logs", {
  name: "/ecs/vectra",
  retentionInDays: 7,
});

// ── Task Definition ──
const taskDefinition = new aws.ecs.TaskDefinition("vectra-task", {
  family: "vectra",
  networkMode: "awsvpc",
  requiresCompatibilities: ["FARGATE"],
  cpu,
  memory,
  executionRoleArn: taskExecutionRole.arn,
  taskRoleArn: taskRole.arn,
  volumes: [{
    name: "vectra-data",
    efsVolumeConfiguration: {
      fileSystemId: efs.id,
      transitEncryption: "ENABLED",
      authorizationConfig: {
        accessPointId: efsAccessPoint.id,
        iam: "DISABLED",
      },
    },
  }],
  containerDefinitions: pulumi.all([
    sessionSecret,
    graphqlSecret,
    adminSecret,
    openaiApiKey,
    pineconeApiKey,
    logGroup.name,
  ]).apply(([sessSecret, gqlSecret, admSecret, oaiKey, pineKey, logGroupName]) =>
    JSON.stringify([
      {
        name: "backend",
        image: `${ecrRegistry}/${ecrRepository}:${backendTag}`,
        essential: true,
        portMappings: [{ containerPort: 3000, protocol: "tcp" }],
        mountPoints: [{
          sourceVolume: "vectra-data",
          containerPath: "/data",
          readOnly: false,
        }],
        environment: [
          { name: "APP_ENV", value: "production" },
          { name: "SERVER__HOST", value: "0.0.0.0" },
          { name: "SERVER__PORT", value: "3000" },
          { name: "DATABASE__URL", value: "file:/data/blog.db" },
          { name: "AUTH__RP_ID", value: rpId },
          { name: "AUTH__RP_ORIGIN", value: rpOrigin },
          { name: "AUTH__SESSION_SECRET", value: sessSecret },
          { name: "AUTH__ADMIN_USERNAME", value: adminUsername },
          { name: "AUTH__ADMIN_DISPLAY_NAME", value: "Administrator" },
          { name: "SECURITY__GRAPHQL_SECRET", value: gqlSecret },
          { name: "SECURITY__ADMIN_SECRET", value: admSecret },
          { name: "OPENAI__API_KEY", value: oaiKey },
          { name: "PINECONE__API_KEY", value: pineKey },
          { name: "PINECONE__INDEX_HOST", value: pineconeIndexHost },
          { name: "RUST_LOG", value: "backend=info,tower_http=info" },
        ],
        healthCheck: {
          command: ["CMD-SHELL", "curl -f http://localhost:3000/health || exit 1"],
          interval: 30,
          timeout: 5,
          retries: 3,
          startPeriod: 10,
        },
        logConfiguration: {
          logDriver: "awslogs",
          options: {
            "awslogs-group": logGroupName,
            "awslogs-region": "eu-west-1",
            "awslogs-stream-prefix": "backend",
          },
        },
      },
      {
        name: "frontend",
        image: `${ecrRegistry}/${ecrRepository}:${frontendTag}`,
        essential: true,
        dependsOn: [{ containerName: "backend", condition: "HEALTHY" }],
        portMappings: [{ containerPort: 80, protocol: "tcp" }],
        environment: [
          { name: "HOST", value: "0.0.0.0" },
          { name: "PORT", value: "80" },
          { name: "PUBLIC_BACKEND_URL", value: "http://localhost:3000" },
          { name: "GRAPHQL_SECRET", value: gqlSecret },
          { name: "ADMIN_SECRET", value: admSecret },
          { name: "SITE_URL", value: siteUrl },
        ],
        healthCheck: {
          command: ["CMD-SHELL", "node -e \"fetch('http://localhost:80/health').then(r=>{process.exit(r.ok?0:1)}).catch(()=>process.exit(1))\""],
          interval: 30,
          timeout: 5,
          retries: 3,
          startPeriod: 15,
        },
        logConfiguration: {
          logDriver: "awslogs",
          options: {
            "awslogs-group": logGroupName,
            "awslogs-region": "eu-west-1",
            "awslogs-stream-prefix": "frontend",
          },
        },
      },
    ])
  ),
});

// ── ECS Service ──
const service = new aws.ecs.Service("vectra-service-v2", {
  name: "vectra",
  cluster: clusterArn,
  taskDefinition: taskDefinition.arn,
  desiredCount: 1,
  launchType: "FARGATE",
  networkConfiguration: {
    assignPublicIp: true,
    subnets: subnetIds,
    securityGroups: [sg.id],
  },
  loadBalancers: [{
    targetGroupArn: targetGroup.arn,
    containerName: "frontend",
    containerPort: 80,
  }],
  deploymentMinimumHealthyPercent: 100,
  deploymentMaximumPercent: 200,
  deploymentCircuitBreaker: {
    enable: true,
    rollback: true,
  },
  forceNewDeployment: true,
});

// ── Exports ──
export const serviceName = service.name;
export const securityGroupId = sg.id;
export const logGroupName = logGroup.name;
export const taskDefinitionArn = taskDefinition.arn;
export const elasticIp = eip.publicIp;
export const nlbDns = nlb.dnsName;
