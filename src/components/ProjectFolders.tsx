import { FolderPlus, X } from "lucide-react";
import { useState } from "react";
import type { RefusedFolder } from "../backend/contracts";
import { refusalMessage } from "../features/categories";
import { shortenHome } from "../features/format";
import { Button } from "./ui/Button";

/** Adding and taking out project folders, with what the last change couldn't do. */
export function useProjectFolderChanges(
  onAdd: () => Promise<RefusedFolder[]>,
  onRemove: (folder: string) => Promise<RefusedFolder[]>,
) {
  const [refused, setRefused] = useState<RefusedFolder[]>([]);
  const [error, setError] = useState<string | null>(null);
  // While the open panel is up, or the change is being saved.
  const [changing, setChanging] = useState(false);

  const run = async (change: () => Promise<RefusedFolder[]>) => {
    setChanging(true);
    setError(null);
    try {
      setRefused(await change());
    } catch (cause) {
      setRefused([]);
      setError(String(cause));
    } finally {
      setChanging(false);
    }
  };

  return {
    refused,
    error,
    changing,
    add: () => run(onAdd),
    remove: (folder: string) => run(() => onRemove(folder)),
  };
}

export type ProjectFolderChanges = ReturnType<typeof useProjectFolderChanges>;

/** The project folders, each with a button that takes it out, and one that adds more. */
export function ProjectFolderList({
  folders,
  home,
  changes,
  busy,
}: {
  folders: readonly string[];
  home: string;
  changes: ProjectFolderChanges;
  busy: boolean;
}) {
  return (
    <div className="mt-3 flex flex-wrap items-center gap-1.5">
      <span className="mr-1 text-[12px] text-zinc-500">探すフォルダ</span>
      {folders.map((folder) => {
        const label = shortenHome(folder, home);
        return (
          <span
            key={folder}
            className="inline-flex h-7 min-w-0 items-center gap-0.5 rounded-md border border-zinc-200 bg-zinc-50 pr-0.5 pl-2.5 text-[12px] dark:border-zinc-700 dark:bg-zinc-800/60"
          >
            <span className="max-w-72 truncate" title={folder}>
              {label}
            </span>
            <button
              type="button"
              title="探す場所から外す"
              aria-label={`${label} を探す場所から外す`}
              disabled={busy || changes.changing}
              onClick={() => void changes.remove(folder)}
              className="rounded p-1 text-zinc-400 hover:bg-zinc-200 hover:text-zinc-700 disabled:pointer-events-none disabled:opacity-40 dark:hover:bg-zinc-700 dark:hover:text-zinc-200"
            >
              <X className="size-3" aria-hidden />
            </button>
          </span>
        );
      })}
      <Button
        size="sm"
        variant="ghost"
        onClick={() => void changes.add()}
        disabled={busy || changes.changing}
      >
        <FolderPlus className="size-3.5" aria-hidden />
        フォルダを追加…
      </Button>
    </div>
  );
}

/** What the last change of the project folders couldn't do, if anything. */
export function FolderNotes({ changes, home }: { changes: ProjectFolderChanges; home: string }) {
  if (changes.refused.length === 0 && !changes.error) {
    return null;
  }
  return (
    <ul className="mt-2 space-y-0.5 text-[12px] leading-relaxed text-amber-700 dark:text-amber-400">
      {changes.refused.map((refused) => (
        <li key={refused.path}>{refusalMessage(refused, home)}</li>
      ))}
      {changes.error && <li>フォルダを変更できませんでした: {changes.error}</li>}
    </ul>
  );
}
