// TypeScript "interfaces" describe the shape of data. They exist only at compile
// time and mirror the JSON the Rust backend sends (see backend/src/models.rs).
// If you misspell a field anywhere in the app, the compiler tells you.

export interface Link {
  code: string;
  short_url: string;
  target_url: string;
  created_at: string; // "YYYY-MM-DD HH:MM:SS", in UTC
  click_count: number;
}

export interface DayCount {
  day: string; // "YYYY-MM-DD"
  clicks: number;
}

export interface ReferrerCount {
  referrer: string;
  clicks: number;
}

export interface Stats {
  code: string;
  total_clicks: number;
  clicks_by_day: DayCount[];
  top_referrers: ReferrerCount[];
}

// The body we send to POST /api/links. `?` means the field is optional.
export interface CreateLinkInput {
  url: string;
  custom_code?: string;
}
