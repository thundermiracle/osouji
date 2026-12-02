import {
  AppWindow,
  Archive,
  Download,
  FolderCode,
  type LucideIcon,
  Package,
  ScrollText,
} from "lucide-react";
import type { CategoryId, CleanupItem, ItemHint, ScanIssue } from "../backend/contracts";
import { baseName } from "./format";
import type { SortOrder } from "./selection";

export interface CategoryInfo {
  title: string;
  description: string;
  icon: LucideIcon;
  /** Tailwind background of the icon tile. */
  tint: string;
  /** Scanned only when asked, because macOS first asks the user to allow access. */
  onDemand?: boolean;
  /** Installed apps aren't junk, so they stay out of the overview's total of files found. */
  notJunk?: boolean;
}

export const CATEGORY_IDS: readonly CategoryId[] = [
  "applications",
  "appCaches",
  "devCaches",
  "logs",
  "projectArtifacts",
  "downloads",
];

export const CATEGORY_INFO: Record<CategoryId, CategoryInfo> = {
  appCaches: {
    title: "アプリのキャッシュ",
    description:
      "アプリが表示や処理を速くするために保存しているデータです。消してもアプリが必要なときに作り直します。Apple のサービスが使うものなど、念のため未選択にしている項目があります。",
    icon: Archive,
    tint: "bg-orange-500",
  },
  devCaches: {
    title: "開発ツールのキャッシュ",
    description:
      "npm・pnpm・Cargo・Homebrew・uv などがダウンロードしたパッケージのキャッシュです。消しても、次に使うときにダウンロードし直されます。どのツールのものか分からないものや、作り直せないものが入りうるものは未選択にしています。",
    icon: Package,
    tint: "bg-emerald-600",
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
  downloads: {
    title: "ダウンロード",
    description:
      "ダウンロードフォルダの中身です。必要なファイルも混ざっているので、最初は何も選択していません。インストーラ（.dmg・.pkg）や、ずっと前に追加したものから選んでください。",
    icon: Download,
    tint: "bg-blue-500",
    onDemand: true,
  },
  applications: {
    title: "アプリケーション",
    description:
      "使っていないアプリを、設定やキャッシュなど ~/Library に残る関連ファイルと一緒にゴミ箱に入れます。起動中のアプリ、Apple のアプリ、App Store やインストーラで入れたアプリ（管理者権限が必要）、別のアカウントのアプリは選べません。それらは Finder から削除してください。",
    icon: AppWindow,
    tint: "bg-cyan-600",
    notJunk: true,
  },
};

/** "caution" hints explain why an item starts unchecked; "info" ones just say what it is. */
export type HintTone = "caution" | "info";

export const HINT_INFO: Record<ItemHint, { label: string; explanation: string; tone: HintTone }> = {
  appleService: {
    label: "Apple",
    explanation:
      "macOS や Apple のサービスが使っているキャッシュです。消しても通常は作り直されますが、念のため未選択にしています。",
    tone: "caution",
  },
  keepsState: {
    label: "設定を含む",
    explanation:
      "キャッシュの場所にありますが、ブラウザのプロファイルなど消すと困るデータも入っています。",
    tone: "caution",
  },
  virtualEnv: {
    label: "Python 仮想環境",
    explanation:
      "手で追加したパッケージが入っているかもしれません。pyproject.toml や requirements.txt から作り直せるか確かめてから選んでください。",
    tone: "caution",
  },
  unknownTool: {
    label: "不明なツール",
    explanation:
      "どのツールのものか分からないため未選択にしています。中身を確かめてから選んでください。",
    tone: "caution",
  },
  mayHoldLocalWork: {
    label: "手元の成果物",
    explanation:
      "mvn install した成果物や、pod repo add したリポジトリなど、ダウンロードし直せないものが入っていることがあります。",
    tone: "caution",
  },
  readOnlyFiles: {
    label: "書き込み禁止",
    explanation:
      "中身が書き込み禁止になっていて、ゴミ箱を空にするときに失敗することがあります。Go なら go clean -modcache で消せます。",
    tone: "caution",
  },
  largeDownloads: {
    label: "大きなダウンロード",
    explanation: "AI のモデルなど、ダウンロードし直すと時間がかかるものです。",
    tone: "caution",
  },
  installer: {
    label: "インストーラ",
    explanation: "アプリのインストールが済んでいれば、もう要りません。",
    tone: "info",
  },
  partialDownload: {
    label: "途中のダウンロード",
    explanation: "ダウンロードが途中で止まったファイルです。",
    tone: "info",
  },
  appleApp: {
    label: "Apple",
    explanation: "Apple のアプリです。ここからは削除しません。",
    tone: "caution",
  },
  appRunning: {
    label: "起動中",
    explanation: "起動中のアプリは削除できません。終了してから再スキャンしてください。",
    tone: "caution",
  },
  appNeedsAdmin: {
    label: "管理者権限が必要",
    explanation:
      "App Store やインストーラで入れたアプリで、削除には管理者のパスワードが要ります。Finder でゴミ箱に入れてください。",
    tone: "caution",
  },
  appOtherAccount: {
    label: "別のアカウント",
    explanation:
      "この Mac の別のアカウントが入れたアプリです。そのアカウントの人が使っているかもしれないので、ここからは削除しません。",
    tone: "caution",
  },
};

export interface DateColumn {
  label: string;
  of: (item: CleanupItem) => number | null;
}

const DATE_ADDED: DateColumn = { label: "追加日", of: (item) => item.addedMs };
const LAST_USED: DateColumn = { label: "最終使用", of: (item) => item.lastUsedMs };
const LAST_MODIFIED: DateColumn = { label: "最終更新", of: (item) => item.lastModifiedMs };

/**
 * The date a category's list shows. Downloads use the date added: a folder unzipped yesterday
 * can hold files last modified years ago. Apps use when they were last opened.
 */
export function dateColumn(category: CategoryId): DateColumn {
  if (category === "downloads") {
    return DATE_ADDED;
  }
  return category === "applications" ? LAST_USED : LAST_MODIFIED;
}

/**
 * How a category's list starts out sorted: apps by when they were last opened, the longest
 * unused first, since those are the ones to uninstall; everything else largest first.
 */
export function defaultSort(category: CategoryId): SortOrder {
  return category === "applications"
    ? { key: "date", descending: false }
    : { key: "size", descending: true };
}

export function issueMessage(category: CategoryId, issue: ScanIssue): string {
  if (issue === "permissionDenied") {
    return category === "downloads"
      ? "ダウンロードフォルダへのアクセスが許可されていません。システム設定の「プライバシーとセキュリティ」→「ファイルとフォルダ」で、Osouji の「ダウンロードフォルダ」をオンにしてください。"
      : "macOS にアクセスを拒否されました。システム設定の「プライバシーとセキュリティ」→「フルディスクアクセス」で Osouji を許可すると読めるようになります。";
  }
  return category === "projectArtifacts"
    ? "プロジェクトのフォルダ（~/Code、~/Projects など）が見つかりませんでした。"
    : "フォルダが見つかりませんでした。";
}

/**
 * The name shown for an item: its project's folder for project artifacts, the tool for dev
 * caches, the app's name without ".app" for apps, else its own name.
 */
export function itemTitle(item: CleanupItem): string {
  if (item.category === "projectArtifacts" && item.project) {
    return baseName(item.project);
  }
  if (item.category === "applications") {
    return item.name.replace(/\.app$/, "");
  }
  return item.tool ?? item.name;
}
