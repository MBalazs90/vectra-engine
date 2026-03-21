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

// ── Security Group (Cloudflare only) ──
const sg = new aws.ec2.SecurityGroup("vectra-sg", {
  vpcId,
  description: "Vectra - allow traffic from Cloudflare only",
  ingress: [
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

// ── Elastic IP (static IP — survives deploys) ──
const eip = new aws.ec2.Eip("vectra-eip", {
  domain: "vpc",
  tags: { Name: "vectra" },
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

// ── Lambda: attach EIP to new Fargate tasks ──
const eipLambdaRole = new aws.iam.Role("vectra-eip-lambda-role", {
  assumeRolePolicy: JSON.stringify({
    Version: "2012-10-17",
    Statement: [{
      Effect: "Allow",
      Principal: { Service: "lambda.amazonaws.com" },
      Action: "sts:AssumeRole",
    }],
  }),
});

new aws.iam.RolePolicyAttachment("vectra-eip-lambda-basic", {
  role: eipLambdaRole.name,
  policyArn: "arn:aws:iam::aws:policy/service-role/AWSLambdaBasicExecutionRole",
});

new aws.iam.RolePolicy("vectra-eip-lambda-policy", {
  role: eipLambdaRole.id,
  policy: pulumi.interpolate`{
    "Version": "2012-10-17",
    "Statement": [
      {
        "Effect": "Allow",
        "Action": [
          "ecs:DescribeTasks",
          "ec2:DescribeNetworkInterfaces",
          "ec2:AssociateAddress",
          "ec2:DisassociateAddress",
          "ec2:DescribeAddresses"
        ],
        "Resource": "*"
      }
    ]
  }`,
});

const eipLambda = new aws.lambda.Function("vectra-eip-attacher", {
  runtime: "nodejs20.x",
  handler: "index.handler",
  role: eipLambdaRole.arn,
  timeout: 60,
  environment: {
    variables: {
      ALLOCATION_ID: eip.allocationId,
      SERVICE_NAME: "vectra",
    },
  },
  code: new pulumi.asset.AssetArchive({
    "index.mjs": new pulumi.asset.StringAsset(`
import { ECSClient, DescribeTasksCommand } from "@aws-sdk/client-ecs";
import { EC2Client, DescribeNetworkInterfacesCommand, AssociateAddressCommand, DescribeAddressesCommand, DisassociateAddressCommand } from "@aws-sdk/client-ec2";

const ecs = new ECSClient();
const ec2 = new EC2Client();

export async function handler(event) {
  console.log("Event:", JSON.stringify(event));

  const detail = event.detail;
  if (!detail) return;

  // Only act on RUNNING tasks for our service
  const group = detail.group || "";
  if (!group.includes(process.env.SERVICE_NAME)) return;
  if (detail.lastStatus !== "RUNNING") return;

  const clusterArn = detail.clusterArn;
  const taskArn = detail.taskArn;

  // Wait a moment for ENI to be fully attached
  await new Promise(r => setTimeout(r, 5000));

  // Get task details to find the ENI
  const taskResp = await ecs.send(new DescribeTasksCommand({
    cluster: clusterArn,
    tasks: [taskArn],
  }));

  const task = taskResp.tasks?.[0];
  if (!task) { console.log("Task not found"); return; }

  const eniDetail = task.attachments
    ?.flatMap(a => a.details || [])
    ?.find(d => d.name === "networkInterfaceId");

  if (!eniDetail?.value) { console.log("No ENI found"); return; }
  const eniId = eniDetail.value;
  console.log("Task ENI:", eniId);

  // Disassociate EIP from old ENI if currently associated
  const addrResp = await ec2.send(new DescribeAddressesCommand({
    AllocationIds: [process.env.ALLOCATION_ID],
  }));
  const addr = addrResp.Addresses?.[0];
  if (addr?.AssociationId) {
    console.log("Disassociating from old ENI:", addr.NetworkInterfaceId);
    await ec2.send(new DisassociateAddressCommand({
      AssociationId: addr.AssociationId,
    }));
    await new Promise(r => setTimeout(r, 2000));
  }

  // Associate EIP with new task's ENI
  console.log("Associating EIP with ENI:", eniId);
  await ec2.send(new AssociateAddressCommand({
    AllocationId: process.env.ALLOCATION_ID,
    NetworkInterfaceId: eniId,
    AllowReassociation: true,
  }));

  console.log("EIP associated successfully");
}
`),
  }),
});

// EventBridge rule: trigger Lambda when ECS task reaches RUNNING state
const ecsTaskRule = new aws.cloudwatch.EventRule("vectra-task-running", {
  eventPattern: JSON.stringify({
    source: ["aws.ecs"],
    "detail-type": ["ECS Task State Change"],
    detail: {
      clusterArn: [clusterArn],
      lastStatus: ["RUNNING"],
      group: [`service:vectra`],
    },
  }),
});

new aws.cloudwatch.EventTarget("vectra-eip-target", {
  rule: ecsTaskRule.name,
  arn: eipLambda.arn,
});

new aws.lambda.Permission("vectra-eip-eventbridge", {
  action: "lambda:InvokeFunction",
  function: eipLambda.name,
  principal: "events.amazonaws.com",
  sourceArn: ecsTaskRule.arn,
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
    sessionSecret, graphqlSecret, adminSecret, openaiApiKey, logGroup.name,
  ]).apply(([sessSecret, gqlSecret, admSecret, oaiKey, logGroupName]) =>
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
const service = new aws.ecs.Service("vectra-service", {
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
