import * as pulumi from "@pulumi/pulumi";

export interface InfraConfig {
  vpcId: string;
  subnetIds: string[];
  clusterArn: string;
  ecrRegistry: string;
  ecrRepository: string;
  rpId: string;
  rpOrigin: string;
  siteUrl: string;
  adminUsername: string;
  cpu: string;
  memory: string;
  backendTag: string;
  frontendTag: string;
  sessionSecret: pulumi.Output<string>;
  graphqlSecret: pulumi.Output<string>;
  adminSecret: pulumi.Output<string>;
  openaiApiKey: pulumi.Output<string>;
  pineconeApiKey: pulumi.Output<string>;
  pineconeIndexHost: string;
}

export function loadConfig(): InfraConfig {
  const config = new pulumi.Config();

  return {
    vpcId: config.require("vpcId"),
    subnetIds: config.requireObject<string[]>("subnetIds"),
    clusterArn: config.require("clusterArn"),
    ecrRegistry: config.require("ecrRegistry"),
    ecrRepository: config.require("ecrRepository"),
    rpId: config.require("rpId"),
    rpOrigin: config.require("rpOrigin"),
    siteUrl: config.require("siteUrl"),
    adminUsername: config.get("adminUsername") || "admin",
    cpu: config.get("cpu") || "512",
    memory: config.get("memory") || "1024",
    backendTag: config.get("backendTag") || "latest",
    frontendTag: config.get("frontendTag") || "latest",
    sessionSecret: config.requireSecret("sessionSecret"),
    graphqlSecret: config.getSecret("graphqlSecret") || pulumi.output(""),
    adminSecret: config.getSecret("adminSecret") || pulumi.output(""),
    openaiApiKey: config.getSecret("openaiApiKey") || pulumi.output(""),
    pineconeApiKey: config.getSecret("pineconeApiKey") || pulumi.output(""),
    pineconeIndexHost: config.get("pineconeIndexHost") || "",
  };
}
