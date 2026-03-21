import * as aws from "@pulumi/aws";

export interface IngressResources {
  eip: aws.ec2.Eip;
  nlb: aws.lb.LoadBalancer;
  targetGroup: aws.lb.TargetGroup;
}

export function createIngress(vpcId: string, subnetIds: string[]): IngressResources {
  const eip = new aws.ec2.Eip("vectra-eip", {
    domain: "vpc",
    tags: { Name: "vectra" },
  });

  const nlb = new aws.lb.LoadBalancer("vectra-nlb", {
    loadBalancerType: "network",
    subnetMappings: subnetIds.map((subnetId) => ({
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
    defaultActions: [{ type: "forward", targetGroupArn: targetGroup.arn }],
  });

  return { eip, nlb, targetGroup };
}
