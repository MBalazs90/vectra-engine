import * as aws from "@pulumi/aws";

export interface OpsResources {
  taskExecutionRole: aws.iam.Role;
  taskRole: aws.iam.Role;
  logGroup: aws.cloudwatch.LogGroup;
}

export function createOpsResources(): OpsResources {
  const taskExecutionRole = new aws.iam.Role("vectra-task-execution-role", {
    assumeRolePolicy: JSON.stringify({
      Version: "2012-10-17",
      Statement: [
        {
          Effect: "Allow",
          Principal: { Service: "ecs-tasks.amazonaws.com" },
          Action: "sts:AssumeRole",
        },
      ],
    }),
  });

  new aws.iam.RolePolicyAttachment("vectra-task-execution-policy", {
    role: taskExecutionRole.name,
    policyArn: "arn:aws:iam::aws:policy/service-role/AmazonECSTaskExecutionRolePolicy",
  });

  const taskRole = new aws.iam.Role("vectra-task-role", {
    assumeRolePolicy: JSON.stringify({
      Version: "2012-10-17",
      Statement: [
        {
          Effect: "Allow",
          Principal: { Service: "ecs-tasks.amazonaws.com" },
          Action: "sts:AssumeRole",
        },
      ],
    }),
  });

  const logGroup = new aws.cloudwatch.LogGroup("vectra-logs", {
    name: "/ecs/vectra",
    retentionInDays: 7,
  });

  return { taskExecutionRole, taskRole, logGroup };
}
