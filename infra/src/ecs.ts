import * as aws from "@pulumi/aws";
import * as pulumi from "@pulumi/pulumi";

import type { InfraConfig } from "./config";
import type { StorageResources } from "./storage";
import type { OpsResources } from "./ops";

export interface ComputeResources {
  taskDefinition: aws.ecs.TaskDefinition;
  service: aws.ecs.Service;
}

export interface ComputeArgs {
  config: InfraConfig;
  appSecurityGroup: aws.ec2.SecurityGroup;
  storage: StorageResources;
  ops: OpsResources;
  clusterArn: string;
  subnetIds: string[];
  targetGroup: aws.lb.TargetGroup;
}

export function createCompute(args: ComputeArgs): ComputeResources {
  const { config, appSecurityGroup, storage, ops, clusterArn, subnetIds, targetGroup } = args;

  const taskDefinition = new aws.ecs.TaskDefinition("vectra-task", {
    family: "vectra",
    networkMode: "awsvpc",
    requiresCompatibilities: ["FARGATE"],
    cpu: config.cpu,
    memory: config.memory,
    executionRoleArn: ops.taskExecutionRole.arn,
    taskRoleArn: ops.taskRole.arn,
    volumes: [
      {
        name: "vectra-data",
        efsVolumeConfiguration: {
          fileSystemId: storage.efs.id,
          transitEncryption: "ENABLED",
          authorizationConfig: {
            accessPointId: storage.efsAccessPoint.id,
            iam: "DISABLED",
          },
        },
      },
    ],
    containerDefinitions: pulumi
      .all([
        config.sessionSecret,
        config.graphqlSecret,
        config.adminSecret,
        config.openaiApiKey,
        config.pineconeApiKey,
        ops.logGroup.name,
      ])
      .apply(([sessSecret, gqlSecret, admSecret, oaiKey, pineKey, logGroupName]) =>
        JSON.stringify([
          {
            name: "backend",
            image: `${config.ecrRegistry}/${config.ecrRepository}:${config.backendTag}`,
            essential: true,
            portMappings: [{ containerPort: 3000, protocol: "tcp" }],
            mountPoints: [
              {
                sourceVolume: "vectra-data",
                containerPath: "/data",
                readOnly: false,
              },
            ],
            environment: [
              { name: "APP_ENV", value: "production" },
              { name: "SERVER__HOST", value: "0.0.0.0" },
              { name: "SERVER__PORT", value: "3000" },
              { name: "DATABASE__URL", value: "file:/data/blog.db" },
              { name: "AUTH__RP_ID", value: config.rpId },
              { name: "AUTH__RP_ORIGIN", value: config.rpOrigin },
              { name: "AUTH__SESSION_SECRET", value: sessSecret },
              { name: "AUTH__ADMIN_USERNAME", value: config.adminUsername },
              { name: "AUTH__ADMIN_DISPLAY_NAME", value: "Administrator" },
              { name: "SECURITY__GRAPHQL_SECRET", value: gqlSecret },
              { name: "SECURITY__ADMIN_SECRET", value: admSecret },
              { name: "OPENAI__API_KEY", value: oaiKey },
              { name: "PINECONE__API_KEY", value: pineKey },
              { name: "PINECONE__INDEX_HOST", value: config.pineconeIndexHost },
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
            image: `${config.ecrRegistry}/${config.ecrRepository}:${config.frontendTag}`,
            essential: true,
            dependsOn: [{ containerName: "backend", condition: "HEALTHY" }],
            portMappings: [{ containerPort: 80, protocol: "tcp" }],
            environment: [
              { name: "HOST", value: "0.0.0.0" },
              { name: "PORT", value: "80" },
              { name: "PUBLIC_BACKEND_URL", value: "http://localhost:3000" },
              { name: "GRAPHQL_SECRET", value: gqlSecret },
              { name: "ADMIN_SECRET", value: admSecret },
              { name: "SITE_URL", value: config.siteUrl },
            ],
            healthCheck: {
              command: [
                "CMD-SHELL",
                "node -e \"fetch('http://localhost:80/health').then(r=>{process.exit(r.ok?0:1)}).catch(()=>process.exit(1))\"",
              ],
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
        ]),
      ),
  });

  const service = new aws.ecs.Service("vectra-service-v2", {
    name: "vectra",
    cluster: clusterArn,
    taskDefinition: taskDefinition.arn,
    desiredCount: 1,
    launchType: "FARGATE",
    networkConfiguration: {
      assignPublicIp: true,
      subnets: subnetIds,
      securityGroups: [appSecurityGroup.id],
    },
    loadBalancers: [
      {
        targetGroupArn: targetGroup.arn,
        containerName: "frontend",
        containerPort: 80,
      },
    ],
    deploymentMinimumHealthyPercent: 100,
    deploymentMaximumPercent: 200,
    deploymentCircuitBreaker: {
      enable: true,
      rollback: true,
    },
    forceNewDeployment: true,
  });

  return { taskDefinition, service };
}
