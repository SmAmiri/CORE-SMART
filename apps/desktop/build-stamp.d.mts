// Types for build-stamp.mjs, which stays plain JavaScript because the desktop
// package has no Node type definitions in its type-checked tree.

export type GitState = { commit: string; dirty: boolean };

export type BuildStamp = {
  commit: string;
  dirty: boolean;
  builtAt: string;
  text: string;
};

export function readGitState(cwd: string): GitState;

export function formatBuildTime(date: Date): string;

export function formatBuildStamp(parts: {
  commit: string;
  dirty: boolean;
  builtAt: string;
}): string;

export function computeBuildStamp(options?: {
  cwd?: string;
  now?: Date;
  git?: (cwd: string) => GitState;
}): BuildStamp;

export function computeBuildStampHere(options?: {
  now?: Date;
  git?: (cwd: string) => GitState;
}): BuildStamp;
