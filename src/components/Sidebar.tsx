import clsx from "clsx";
import {
  FlaskConical,
  Gauge,
  type LucideIcon,
  PanelLeftClose,
  PanelLeftOpen,
  RefreshCw,
} from "lucide-react";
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
  /** Shows only the icons, with each name in a tooltip. */
  collapsed: boolean;
  onNavigate: (view: View) => void;
  onRescan: () => void;
  onToggleCollapsed: () => void;
}

export function Sidebar({
  view,
  categories,
  environment,
  scanning,
  cleaning,
  collapsed,
  onNavigate,
  onRescan,
  onToggleCollapsed,
}: SidebarProps) {
  // Installed apps aren't junk, so they don't count toward what was found.
  const found = CATEGORY_IDS.filter((id) => !CATEGORY_INFO[id].notJunk).reduce(
    (sum, id) => sum + totalBytes(categories[id].scan?.items ?? []),
    0,
  );
  const fixture = environment?.fixtureMode ? `テスト用フォルダを使用中: ${environment.home}` : null;

  return (
    <aside
      className={clsx(
        // Above the main pane, so the collapsed sidebar's tooltips can reach over it.
        "relative z-20 flex shrink-0 flex-col border-r border-zinc-200 bg-zinc-100/70 transition-[width] duration-200 ease-out dark:border-zinc-800 dark:bg-zinc-950/50",
        collapsed ? "w-17" : "w-70",
      )}
    >
      {/* Room for the window's traffic lights; dragging here moves the window. */}
      <div data-tauri-drag-region className="h-[52px] shrink-0" />
      <nav
        className={clsx(
          "flex-1 space-y-0.5 px-2.5",
          collapsed ? "overflow-visible" : "overflow-y-auto",
        )}
      >
        <SidebarRow
          collapsed={collapsed}
          active={view === "overview"}
          icon={Gauge}
          tint="bg-teal-500"
          title="概要"
          size={formatBytes(found)}
          busy={scanning}
          onClick={() => onNavigate("overview")}
        />
        {collapsed ? (
          <hr className="mx-2 my-3 border-zinc-200 dark:border-zinc-800" />
        ) : (
          <p className="px-2 pt-5 pb-1 text-[11px] font-medium text-zinc-400 dark:text-zinc-500">
            カテゴリ
          </p>
        )}
        {CATEGORY_IDS.map((id) => {
          const info = CATEGORY_INFO[id];
          const state = categories[id];
          return (
            <SidebarRow
              key={id}
              collapsed={collapsed}
              active={view === id}
              icon={info.icon}
              tint={info.tint}
              title={info.title}
              size={state.scan ? formatBytes(totalBytes(state.scan.items)) : "—"}
              busy={state.status === "scanning"}
              onClick={() => onNavigate(id)}
            />
          );
        })}
      </nav>
      <div
        className={clsx(
          "border-t border-zinc-200 p-2.5 dark:border-zinc-800",
          collapsed ? "flex flex-col items-center gap-1" : "space-y-2",
        )}
      >
        {fixture &&
          (collapsed ? (
            <span className="group relative flex size-9 items-center justify-center rounded-md bg-amber-100 text-amber-900 dark:bg-amber-950/60 dark:text-amber-200">
              <FlaskConical className="size-4" aria-label={fixture} />
              <Tooltip>{fixture}</Tooltip>
            </span>
          ) : (
            <p
              className="flex items-start gap-1.5 rounded-md bg-amber-100 px-2 py-1.5 text-[11px] leading-snug text-amber-900 dark:bg-amber-950/60 dark:text-amber-200"
              title={environment?.home}
            >
              <FlaskConical className="mt-px size-3 shrink-0" aria-hidden />
              <span className="min-w-0 break-all">{fixture}</span>
            </p>
          ))}
        <div className={clsx("flex gap-1", collapsed ? "flex-col" : "items-center")}>
          <FooterButton
            label={scanning ? "スキャン中…" : "再スキャン"}
            iconOnly={collapsed}
            disabled={scanning || cleaning}
            onClick={onRescan}
          >
            <RefreshCw className={clsx("size-3.5", scanning && "animate-spin")} aria-hidden />
          </FooterButton>
          <FooterButton
            label={collapsed ? "サイドバーを広げる（⌃⌘S）" : "アイコンだけにする（⌃⌘S）"}
            iconOnly
            onClick={onToggleCollapsed}
          >
            {collapsed ? (
              <PanelLeftOpen className="size-4" aria-hidden />
            ) : (
              <PanelLeftClose className="size-4" aria-hidden />
            )}
          </FooterButton>
        </div>
      </div>
    </aside>
  );
}

function SidebarRow({
  collapsed,
  active,
  icon,
  tint,
  title,
  size,
  busy,
  onClick,
}: {
  collapsed: boolean;
  active: boolean;
  icon: LucideIcon;
  tint: string;
  title: string;
  size: string;
  busy: boolean;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      aria-current={active ? "page" : undefined}
      aria-label={collapsed ? title : undefined}
      className={clsx(
        "group relative flex w-full items-center rounded-md text-left text-[13px]",
        collapsed ? "justify-center py-1.5" : "gap-2.5 px-2 py-1.5",
        active
          ? "bg-zinc-200 text-zinc-950 dark:bg-zinc-800 dark:text-white"
          : "text-zinc-700 hover:bg-zinc-200/50 dark:text-zinc-300 dark:hover:bg-zinc-800/60",
      )}
    >
      <span className="relative">
        <IconTile icon={icon} tint={tint} size={collapsed ? "md" : "sm"} />
        {collapsed && busy && (
          <span className="absolute -right-1 -bottom-1 rounded-full bg-zinc-100 p-px dark:bg-zinc-900">
            <Spinner className="size-3" />
          </span>
        )}
      </span>
      {collapsed ? (
        <Tooltip>
          {title}
          <span className="ml-2 text-zinc-400 tabular-nums">{busy ? "スキャン中…" : size}</span>
        </Tooltip>
      ) : (
        <>
          <span className="min-w-0 flex-1 truncate">{title}</span>
          <span className="shrink-0 text-[11px] text-zinc-500 tabular-nums">
            {busy ? <Spinner /> : size}
          </span>
        </>
      )}
    </button>
  );
}

function FooterButton({
  label,
  iconOnly,
  disabled = false,
  onClick,
  children,
}: {
  label: string;
  /** Shows just the icon, with the label in a tooltip. */
  iconOnly: boolean;
  disabled?: boolean;
  onClick: () => void;
  children: ReactNode;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      disabled={disabled}
      aria-label={iconOnly ? label : undefined}
      className={clsx(
        "group relative flex shrink-0 items-center justify-center gap-1.5 rounded-md text-[12px] text-zinc-600 hover:bg-zinc-200/70 disabled:opacity-50 dark:text-zinc-300 dark:hover:bg-zinc-800",
        iconOnly ? "size-9" : "flex-1 px-2 py-1.5",
      )}
    >
      {children}
      {iconOnly ? <Tooltip>{label}</Tooltip> : label}
    </button>
  );
}

/** A name shown beside an icon-only control while it is hovered or focused. */
function Tooltip({ children }: { children: ReactNode }) {
  return (
    <span
      aria-hidden
      className="pointer-events-none absolute top-1/2 left-full z-50 ml-2.5 -translate-y-1/2 rounded-md bg-zinc-900 px-2 py-1 text-[12px] font-normal whitespace-nowrap text-white opacity-0 shadow-lg transition-opacity group-hover:opacity-100 group-focus-visible:opacity-100 dark:bg-zinc-700"
    >
      {children}
    </span>
  );
}
