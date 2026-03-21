import { loadConfig } from "./src/config";
import { createCompute } from "./src/ecs";
import { createIngress } from "./src/load-balancer";
import { createAppSecurityGroup, createEfsSecurityGroup } from "./src/network";
import { createOpsResources } from "./src/ops";
import { createStorage } from "./src/storage";

const config = loadConfig();

const appSecurityGroup = createAppSecurityGroup(config.vpcId);
const efsSecurityGroup = createEfsSecurityGroup(config.vpcId, appSecurityGroup);
const storage = createStorage(config.subnetIds, efsSecurityGroup);
const ingress = createIngress(config.vpcId, config.subnetIds);
const ops = createOpsResources();
const compute = createCompute({
  config,
  appSecurityGroup,
  storage,
  ops,
  clusterArn: config.clusterArn,
  subnetIds: config.subnetIds,
  targetGroup: ingress.targetGroup,
});

// ── Exports ──
export const serviceName = compute.service.name;
export const securityGroupId = appSecurityGroup.id;
export const logGroupName = ops.logGroup.name;
export const taskDefinitionArn = compute.taskDefinition.arn;
export const elasticIp = ingress.eip.publicIp;
export const nlbDns = ingress.nlb.dnsName;
