import * as aws from "@pulumi/aws";

const CLOUDFLARE_IPV4 = [
  "173.245.48.0/20",
  "103.21.244.0/22",
  "103.22.200.0/22",
  "103.31.4.0/22",
  "141.101.64.0/18",
  "108.162.192.0/18",
  "190.93.240.0/20",
  "188.114.96.0/20",
  "197.234.240.0/22",
  "198.41.128.0/17",
  "162.158.0.0/15",
  "104.16.0.0/13",
  "104.24.0.0/14",
  "172.64.0.0/13",
  "131.0.72.0/22",
];

export function createAppSecurityGroup(vpcId: string) {
  return new aws.ec2.SecurityGroup("vectra-sg", {
    vpcId,
    description: "Vectra - allow traffic from Cloudflare and NLB health checks",
    ingress: [
      { protocol: "tcp", fromPort: 80, toPort: 80, cidrBlocks: ["10.0.0.0/16"] },
      ...CLOUDFLARE_IPV4.map((cidr) => ({
        protocol: "tcp",
        fromPort: 80,
        toPort: 80,
        cidrBlocks: [cidr],
      })),
      ...CLOUDFLARE_IPV4.map((cidr) => ({
        protocol: "tcp",
        fromPort: 3000,
        toPort: 3000,
        cidrBlocks: [cidr],
      })),
    ],
    egress: [{ protocol: "-1", fromPort: 0, toPort: 0, cidrBlocks: ["0.0.0.0/0"] }],
  });
}

export function createEfsSecurityGroup(vpcId: string, appSecurityGroup: aws.ec2.SecurityGroup) {
  return new aws.ec2.SecurityGroup("vectra-efs-sg", {
    vpcId,
    description: "Vectra EFS - allow NFS from task SG",
    ingress: [
      {
        protocol: "tcp",
        fromPort: 2049,
        toPort: 2049,
        securityGroups: [appSecurityGroup.id],
      },
    ],
    egress: [{ protocol: "-1", fromPort: 0, toPort: 0, cidrBlocks: ["0.0.0.0/0"] }],
  });
}
