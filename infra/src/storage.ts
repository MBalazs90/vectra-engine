import * as aws from "@pulumi/aws";

export interface StorageResources {
  efs: aws.efs.FileSystem;
  efsAccessPoint: aws.efs.AccessPoint;
  mountTargets: aws.efs.MountTarget[];
}

export function createStorage(
  subnetIds: string[],
  efsSecurityGroup: aws.ec2.SecurityGroup,
): StorageResources {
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
      securityGroups: [efsSecurityGroup.id],
    }),
  );

  const efsAccessPoint = new aws.efs.AccessPoint("vectra-efs-ap", {
    fileSystemId: efs.id,
    posixUser: { uid: 0, gid: 0 },
    rootDirectory: {
      path: "/vectra-data",
      creationInfo: { ownerUid: 0, ownerGid: 0, permissions: "755" },
    },
  });

  return { efs, efsAccessPoint, mountTargets };
}
