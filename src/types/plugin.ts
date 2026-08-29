export interface PluginToolInfo {
  pluginId: string;
  pluginName: string;
  name: string;
  fullName: string;
  description: string;
  confirm: boolean;
  parameters: Record<string, unknown>;
  kind: string;
}

export interface PluginExecutionResult {
  stdout: string;
  stderr: string;
  exitCode?: number;
}
