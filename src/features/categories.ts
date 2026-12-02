import { Archive, FolderCode, type LucideIcon, ScrollText } from "lucide-react";
import type { CategoryId, CleanupItem, ItemHint, ScanIssue } from "../backend/contracts";
import { baseName } from "./format";

export interface CategoryInfo {
  title: string;
  description: string;
  icon: LucideIcon;
  /** Tailwind background of the icon tile. */
  tint: string;
}

export const CATEGORY_IDS: readonly CategoryId[] = ["appCaches", "logs", "projectArtifacts"];

export const CATEGORY_INFO: Record<CategoryId, CategoryInfo> = {
  appCaches: {
    title: "アプリのキャッシュ",
    description:
      "アプリが表示や処理を速くするために保存しているデータです。消してもアプリが必要なときに作り直します。Apple のサービスが使うものなど、念のため未選択にしている項目があります。",
    icon: Archive,
    tint: "bg-orange-500",
  },
  logs: {
    title: "ログ",
    description:
      "アプリの動作記録やクラッシュレポートです。不具合を調べている途中でなければ消して構いません。",
    icon: ScrollText,
    tint: "bg-slate-500",
  },
  projectArtifacts: {
    title: "開発プロジェクト",
    description:
      "プロジェクトの依存パッケージやビルド結果（node_modules・target・.venv など）です。pnpm install や cargo build でいつでも作り直せますが時間がかかるので、しばらく触っていないプロジェクトから選んでください。",
    icon: FolderCode,
    tint: "bg-indigo-500",
  },
};

export const HINT_INFO: Record<ItemHint, { label: string; explanation: string }> = {
  appleService: {
    label: "Apple",
    explanation:
      "macOS や Apple のサービスが使っているキャッシュです。消しても通常は作り直されますが、念のため未選択にしています。",
  },
  keepsState: {
    label: "設定を含む",
    explanation:
      "キャッシュの場所にありますが、ブラウザのプロファイルなど消すと困るデータも入っています。",
  },
  virtualEnv: {
    label: "Python 仮想環境",
    explanation:
      "手で追加したパッケージが入っているかもしれません。pyproject.toml や requirements.txt から作り直せるか確かめてから選んでください。",
  },
};

export function issueMessage(category: CategoryId, issue: ScanIssue): string {
  if (issue === "permissionDenied") {
    return "macOS にアクセスを拒否されました。システム設定の「プライバシーとセキュリティ」→「フルディスクアクセス」で Osouji を許可すると読めるようになります。";
  }
  return category === "projectArtifacts"
    ? "プロジェクトのフォルダ（~/Code、~/Projects など）が見つかりませんでした。"
    : "フォルダが見つかりませんでした。";
}

/** The name shown for an item: its project's folder for project artifacts, else its own name. */
export function itemTitle(item: CleanupItem): string {
  return item.category === "projectArtifacts" && item.project ? baseName(item.project) : item.name;
}
