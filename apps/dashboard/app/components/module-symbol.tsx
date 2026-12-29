// Decorative line icons only. Module labels and availability come from the listing.
const strokes = new Map([
  ["server-management-and-automation", "M4 3h16v7H4zM4 14h16v7H4zM7 6.5h1M7 17.5h1M13 6.5h4M13 17.5h4"],
  ["tickets-and-transcripts", "M3 5h18v5a2 2 0 0 0 0 4v5H3v-5a2 2 0 1 0 0-4zM14 5v2m0 4v2m0 4v2"],
  ["onboarding-welcome-and-goodbye", "M15 5l1-2m3 5 2-1M5 10l5 5M8 7l5 5M3 12l6 7a6 6 0 0 0 9-1l3-6a1.5 1.5 0 0 0-3-1l-2 2-7-9a1.7 1.7 0 0 0-2 2L6 5a1.8 1.8 0 0 0-2 3l1 2a1.6 1.6 0 0 0-2 2z"],
  ["moderation-and-auto-mod", "M12 2 3 6v5q0 6 9 11 9-5 9-11V6zM8 12l3 3 5-6"],
  ["activity-and-audit-logging", "M2 12h5l4-9 3 18 4-9h4"],
  ["utilities", "M16 3a6 6 0 0 0-7 8L3 17a3 3 0 0 0 4 4l6-7a6 6 0 0 0 8-6l-4 3-4-4z"],
  ["events", "M5 5h14q2 0 2 2v12q0 2-2 2H5q-2 0-2-2V7q0-2 2-2ZM3 10h18M8 3v4M16 3v4M8 15h1m4 0h3"],
  ["translations-and-language-mesh", "M2 6h12M8 3v3m3 0Q10 13 3 17M5 10q2 4 6 6m1 5 5-12 5 12m-8-4h6"],
  ["social-alerts", "M3 10v4h4l12 5V5L7 10zM7 10v4l2 6h3l-1-4M22 10v4"],
  ["engagement-and-fun", "M12 2l3 6 7 1-5 5 1 7-6-3-6 3 1-7-5-5 7-1Z"],
  ["bot-personalizer-and-leaderboard", "M4 7h16v12H4zM12 7V3m-2 0h4M2 11v4m20 0v-4M8 11v2m8-2v2m-6 3h4"],
  ["verification-and-anti-raid", "M12 2l4 3 5 1-1 6 1 5-5 1-4 4-4-4-5-1 1-5-1-6 5-1zM8 12l3 3 5-6"],
  ["auto-responder-and-triggers", "M10 5 3 12l7 7v-5q8 0 11 6Q20 9 10 9z"],
  ["suggestions-and-community-reports", "M9 17C9 14 5 13 5 9a7 7 0 0 1 14 0c0 4-4 5-4 8zM10 21h4m-2-4v-7"],
  ["applications-and-staff-recruitment", "M8 5H4v16h16V5h-4M8 3h8v4H8zM8 12h8M8 16h5"],
  ["booster-perks", "M12 2 4 10l8 12 8-12zM4 10h16M12 2l-3 8 3 12 3-12z"],
  ["sticky-messages", "M4 3h16v12l-6 6H4zM14 21v-6h6M8 8h8m-8 4h4"],
  ["confession-and-anonymous-inbox", "M3 5h18v14H3zM3 6l9 7 9-7M3 18l6-7m12 7-6-7"],
  ["counting-trivia-and-mini-games", "M3 4h18v16H3zM7 8h.5m9 0h.5M7 16h.5m9 0h.5M12 12h.5"],
  ["server-analytics-and-insights", "M4 19V12m5 7V5m6 14V9m5 10V3"],
  ["voice-features", "M9 6a3 3 0 0 1 6 0v5a3 3 0 0 1-6 0zM5 10a7 7 0 0 0 14 0M12 17v4M8 21h8"],
  ["invite-tracking-and-rewards", "M3 21v-2a6 5 0 0 1 12 0v2M13 7a4 4 0 1 1-8 0 4 4 0 1 1 8 0M19 7v6m-3-3h6"],
  ["bump-reminders", "M5 10a7 7 0 1 1 14 0q0 5 2 7H3q2-2 2-7M10 20q2 3 4 0"],
  ["tags-and-canned-responses", "M3 3h9l10 10-9 9L3 12zM9 8a1 1 0 1 1-2 0 1 1 0 1 1 2 0"],
  ["thread-management", "M10 3 7 21M17 3l-3 18M4 8h17M3 16h17"],
  ["music", "M3 5h18v13H3zM8 21h8M8 10h8m-8 4h4"],
  ["community-goals-and-milestones", "M3 21V3h12l-2 4h8l-3 4 3 4H9v-4H3m6 0h4V7"],
  ["trust-and-watchlist-system", "M2 12q10-15 20 0-10 15-20 0zM15 12a3 3 0 1 0-6 0 3 3 0 1 0 6 0"],
  ["member-spotlight-and-server-digest", "M3 6h18v14H3zM7 10h3v4H7zM14 10h3m-3 4h3M7 17h10"],
  ["time-capsule", "M4 3h16M4 21h16M6 3v4l6 5-6 5v4m12-18v4l-6 5 6 5v4"],
  ["role-quiz-and-onboarding-questionnaire", "M4 4h16v13h-8l-5 4v-4H4zM10 9a2 2 0 1 1 3 2l-1 1m0 2h.1"],
  ["cross-server-alliance-tools", "M6 6h5M3 3h5v5H3zM16 3h5v5h-5zM9 16h6v5H9zM8 6h8m-4 0v10"],
  ["advanced-economy-and-mini-games", "M3 7a9 4 0 1 0 18 0 9 4 0 1 0-18 0M3 7v10a9 4 0 0 0 18 0V7M3 12a9 4 0 0 0 18 0"],
  ["collaborative-story", "M3 4q5-1 9 2 4-3 9-2v15q-5-1-9 2-4-3-9-2zM12 6v15"],
  ["dynamic-channel-names", "M3 5h18M12 5v14M8 19h8M3 5v4m18-4v4"],
]);

export function ModuleSymbol({ id }: { id: string }): JSX.Element {
  return (
    <span aria-hidden="true" className="module-symbol">
      <svg width="25" height="25" viewBox="0 0 24 24">
        <path d={strokes.get(id) ?? "M12 3 2 8l10 5 10-5zM2 12l10 5 10-5M2 16l10 5 10-5"} />
      </svg>
    </span>
  );
}
