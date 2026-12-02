import clsx from "clsx";
import { FlaskConical, Gauge, type LucideIcon, RefreshCw } from "lucide-react";
import type { ReactNode } from "react";
import type { EnvironmentInfo } from "../backend/contracts";
import { CATEGORY_IDS, CATEGORY_INFO } from "../features/categories";
import { formatBytes } from "../features/format";
import { totalBytes } from "../features/selection";
import type { CategoryStates } from "../features/useCleanup";
import type { View } from "../features/useHashView";
import { IconTile } from "./ui/IconTile";
import { Spinner } from "./ui/Spinner";

interface SidebarProps {
  view: View;
  categories: CategoryStates;
  environment: EnvironmentInfo | null;
  scanning: boolean;
  /** Rescanning mid-clean would list items that are on their way to the Trash. */
  cleaning: boolean;
  onNavigate: (view: View) => void;
  onRescan: () => void;
}

export function Sidebar({
  view,
  categories,
  environment,
  scanning,
  cleaning,
  onNavigate,
  onRescan,
}: SidebarProps) {
  const found = CATEGORY_IDS.reduce(
    (sum, id) => sum + totalBytes(categories[id].scan?.items ?? []),
    0,
  );

  return (
    <aside className="flex w-70 shrink-0 flex-col border-r border-zinc-200 bg-zinc-100/70 dark:border-zinc-800 dark:bg-zinc-950/50">
      {/* Room for the window's traffic lights; dragging here moves the window. */}
      <div data-tauri-drag-region className="h-[52px] shrink-0" />
      <nav className="flex-1 space-y-0.5 overflow-y-auto px-2.5">
        <SidebarRow
          active={view === "overview"}
          icon={Gauge}
          tint="bg-teal-500"
          title="概要"
          trailing={scanning ? <Spinner /> : formatBytes(found)}
          onClick={() => onNavigate("overview")}
        />
        <p className="px-2 pt-5 pb-1 text-[11px] font-medium text-zinc-400 dark:text-zinc-500">
          カテゴリ
        </p>
        {CATEGORY_IDS.map((id) => {
          const info = CATEGORY_INFO[id];
          const state = categories[id];
          return (
            <SidebarRow
              key={id}
              active={view === id}
              icon={info.icon}
              tint={info.tint}
              title={info.title}
              trailing={
                state.status === "scanning" ? (
                  <Spinner />
                ) : state.scan ? (
                  formatBytes(totalBytes(state.scan.items))
                ) : (
                  "—"
                )
              }
              onClick={() => onNavigate(id)}
            />
          );
        })}
      </nav>
      <div className="space-y-2 border-t border-zinc-200 p-2.5 dark:border-zinc-800">
        {environment?.fixtureMode && (
          <p
            className="flex items-start gap-1.5 rounded-md bg-amber-100 px-2 py-1.5 text-[11px] leading-snug text-amber-900 dark:bg-amber-950/60 dark:text-amber-200"
            title={environment.home}
          >
            <FlaskConical className="mt-px size-3 shrink-0" aria-hidden />
            <span className="min-w-0 break-all">テスト用フォルダを使用中: {environment.home}</span>
          </p>
        )}
        <button
          type="button"
          onClick={onRescan}
          disabled={scanning || cleaning}
          className="flex w-full items-center justify-center gap-1.5 rounded-md px-2 py-1.5 text-[12px] text-zinc-600 hover:bg-zinc-200/70 disabled:opacity-50 dark:text-zinc-300 dark:hover:bg-zinc-800"
        >
          <RefreshCw className={clsx("size-3.5", scanning && "animate-spin")} aria-hidden />
          {scanning ? "スキャン中…" : "再スキャン"}
        </button>
      </div>
    </aside>
  );
}

function SidebarRow({
  active,
  icon,
  tint,
  title,
  trailing,
  onClick,
}: {
  active: boolean;
  icon: LucideIcon;
  tint: string;
  title: string;
  trailing: ReactNode;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-current={active ? "page" : undefined}
      className={clsx(
        "flex w-full items-center gap-2.5 rounded-md px-2 py-1.5 text-left text-[13px]",
        active
          ? "bg-zinc-200 text-zinc-950 dark:bg-zinc-800 dark:text-white"
          : "text-zinc-700 hover:bg-zinc-200/50 dark:text-zinc-300 dark:hover:bg-zinc-800/60",
      )}
    >
      <IconTile icon={icon} tint={tint} size="sm" />
      <span className="min-w-0 flex-1 truncate">{title}</span>
      <span className="shrink-0 text-[11px] text-zinc-500 tabular-nums">{trailing}</span>
    </button>
  );
}
