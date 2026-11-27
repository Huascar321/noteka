import type { IconName } from './icon-set';

export const noteTypes = [
  ['reference', 'Reference'], ['plan', 'Plan'], ['web_clip', 'Web Clip'],
  ['voice', 'Voice Note'], ['journal', 'Journal'], ['daily', 'Daily'],
  ['meeting', 'Meeting'], ['topic_research', 'Topic Research'],
  ['outlier_content', 'Outlier Content'], ['creator_tips', 'Creator Tips'],
  ['tools', 'Tools'], ['book', 'Book'], ['recipe', 'Recipe'],
  ['idea', 'Idea'], ['lecture', 'Lecture'],
] as const;

export const noteTypeLabels: Record<string, string> = Object.fromEntries(noteTypes);

export const noteTypeIcons: Record<(typeof noteTypes)[number][0], IconName> = {
  reference: 'file-text',
  plan: 'list-checks',
  web_clip: 'globe',
  voice: 'mic',
  journal: 'pen',
  daily: 'calendar',
  meeting: 'users',
  topic_research: 'search',
  outlier_content: 'sparkles',
  creator_tips: 'star',
  tools: 'wrench',
  book: 'book',
  recipe: 'coffee',
  idea: 'lightbulb',
  lecture: 'audio',
};
