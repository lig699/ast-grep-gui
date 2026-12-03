export type SupportedLanguage = "typescript" | "javascript" | "rust" | "python";

export interface AstNodeDto {
  id: number;
  kind: string;
  isNamed: boolean;
  text: string | null;
  from: number;
  to: number;
  startLine: number;
  endLine: number;
  children: AstNodeDto[];
}

export interface ParseResponse {
  tree: AstNodeDto;
  nodeCount: number;
  parseTimeMs: number;
}
