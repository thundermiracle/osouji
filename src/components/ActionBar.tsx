import { Trash } from "lucide-react";
import type { CleanupItem, DeleteMode } from "../backend/contracts";
import { formatBytes, formatCount } from "../features/format";
import { totalBytes } from "../features/selection";
import { Button } from "./ui/Button";
import { Spinner } from "./ui/Spinner";

interface ActionBarProps {
  /** Whether the buttons act on every category (the overview) or the one on screen. */
  scope: "all" | "category";
  items: readonly CleanupItem[];
  busy: boolean;
  /** The ways offered: apps only go to the Trash, Docker's items only for good. */
  modes: readonly DeleteMode[];
  onRequest: (mode: DeleteMode) => void;
}

export function ActionBar({ scope, items, busy, modes, onRequest }: ActionBarProps) {
  const none = items.length === 0;
  const trash = modes.includes("trash");

  return (
    <footer className="flex h-14 shrink-0 items-center gap-3 border-t border-zinc-200 bg-zinc-50/80 px-6 dark:border-zinc-800 dark:bg-zinc-950/40">
      <p className="min-w-0 truncate text-[13px] text-zinc-600 dark:text-zinc-300">
        {none ? (
          scope === "all" ? (
            "削除する項目を選んでください"
          ) : (
            "このカテゴリでは何も選択していません"
          )
        ) : (
          <>
            {scope === "all" ? "すべてのカテゴリで " : ""}
            <b className="font-semibold text-zinc-900 tabular-nums dark:text-white">
              {formatCount(items.length)} 項目・{formatBytes(totalBytes(items))}
            </b>{" "}
            を選択中
          </>
        )}
      </p>
      <div className="ml-auto flex items-center gap-2">
        {busy && (
          <span className="flex items-center gap-1.5 text-[12px] text-zinc-500">
            <Spinner />
            処理中…
          </span>
        )}
        {modes.includes("permanent") && (
          <Button
            variant={trash ? "ghostDanger" : "danger"}
            disabled={none || busy}
            onClick={() => onRequest("permanent")}
          >
            完全に削除…
          </Button>
        )}
        {trash && (
          <Button variant="primary" disabled={none || busy} onClick={() => onRequest("trash")}>
            <Trash className="size-4" aria-hidden />
            ゴミ箱に入れる…
          </Button>
        )}
      </div>
    </footer>
  );
}
