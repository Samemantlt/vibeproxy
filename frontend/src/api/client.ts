export interface Subscription {
  id: string;
  name: string;
  url: string;
  last_fetched_at: number | null;
  created_at: number;
  profile_count: number;
}

export interface Profile {
  id: string;
  subscription_id: string | null;
  name: string | null;
  address: string;
  port: number;
  uuid: string;
  network: string | null;
  path: string | null;
  host: string | null;
  tls: boolean;
  sni: string | null;
  fingerprint: string | null;
  flow: string | null;
  raw_uri: string;
  created_at: number;
}

export interface Inbound {
  id: string;
  label: string | null;
  protocol: string;
  bind: string;
  port: number;
  created_at: number;
}

export interface Template {
  id: string;
  name: string;
  description: string | null;
  body: string;
  is_builtin: boolean;
  created_at: number;
  updated_at: number;
}

export interface Session {
  id: string;
  name: string | null;
  template_id: string | null;
  status: 'running' | 'stopped' | 'crashed';
  started_at: number;
  stopped_at: number | null;
  rendered_config: string | null;
}

export interface SessionDetail extends Session {
  outbound_profile_ids: string[];
  inbound_ids: string[];
}

export type Settings = Record<string, string>;

export interface AppEvent {
  type: 'SessionStarted' | 'SessionStopped' | 'SessionCrashed' | 'LogLine' | 'SubscriptionRefreshed';
  data: any;
}

async function request<T>(path: string, options?: RequestInit): Promise<T> {
  const response = await fetch(path, {
    ...options,
    headers: {
      'Content-Type': 'application/json',
      ...(options?.headers || {}),
    },
  });

  if (!response.ok) {
    let errMsg = `Request failed: ${response.status} ${response.statusText}`;
    try {
      const data = await response.json();
      if (data && data.error) {
        errMsg = data.error;
      }
    } catch {
      // Ignore
    }
    throw new Error(errMsg);
  }

  if (response.status === 204) {
    return null as unknown as T;
  }

  return response.json();
}

export const api = {
  // Subscriptions
  getSubscriptions: () => request<Subscription[]>('/api/subscriptions'),
  createSubscription: (name: string, url: string) =>
    request<Subscription>('/api/subscriptions', {
      method: 'POST',
      body: JSON.stringify({ name, url }),
    }),
  deleteSubscription: (id: string) =>
    request<{ deleted: string }>(`/api/subscriptions/${id}`, {
      method: 'DELETE',
    }),
  refreshSubscription: (id: string) =>
    request<{ subscription_id: string; total_uris: number; inserted: number; skipped: number }>(
      `/api/subscriptions/${id}/refresh`,
      { method: 'POST' }
    ),

  // Profiles
  getProfiles: (subscriptionId?: string) => {
    const q = subscriptionId ? `?subscription_id=${encodeURIComponent(subscriptionId)}` : '';
    return request<Profile[]>(`/api/profiles${q}`);
  },
  getProfile: (id: string) => request<Profile>(`/api/profiles/${id}`),
  deleteProfile: (id: string) => request<{ deleted: string }>(`/api/profiles/${id}`, { method: 'DELETE' }),

  // Inbounds
  getInbounds: () => request<Inbound[]>('/api/inbounds'),
  createInbound: (label: string | null, protocol: string, bind: string, port: number) =>
    request<Inbound>('/api/inbounds', {
      method: 'POST',
      body: JSON.stringify({ label, protocol, bind, port }),
    }),
  updateInbound: (id: string, updates: Partial<Omit<Inbound, 'id' | 'created_at'>>) =>
    request<Inbound>(`/api/inbounds/${id}`, {
      method: 'PUT',
      body: JSON.stringify(updates),
    }),
  deleteInbound: (id: string) => request<void>(`/api/inbounds/${id}`, { method: 'DELETE' }),

  // Templates
  getTemplates: () => request<Template[]>('/api/templates'),
  getTemplate: (id: string) => request<Template>(`/api/templates/${id}`),
  createTemplate: (name: string, description: string | null, body: string) =>
    request<Template>('/api/templates', {
      method: 'POST',
      body: JSON.stringify({ name, description, body }),
    }),
  updateTemplate: (id: string, name?: string, description?: string | null, body?: string) =>
    request<Template>(`/api/templates/${id}`, {
      method: 'PUT',
      body: JSON.stringify({ name, description, body }),
    }),
  deleteTemplate: (id: string) => request<void>(`/api/templates/${id}`, { method: 'DELETE' }),
  previewTemplate: (id: string, inbound_ids: string[], outbound_profile_ids: string[]) =>
    request<{ rendered: string }>(`/api/templates/${id}/preview`, {
      method: 'POST',
      body: JSON.stringify({ inbound_ids, outbound_profile_ids }),
    }),

  // Sessions
  getSessions: () => request<SessionDetail[]>('/api/sessions'),
  getSession: (id: string) => request<SessionDetail>(`/api/sessions/${id}`),
  createSession: (template_id: string, inbound_ids: string[], outbound_profile_ids: string[], name?: string) =>
    request<SessionDetail>('/api/sessions', {
      method: 'POST',
      body: JSON.stringify({ name, template_id, inbound_ids, outbound_profile_ids }),
    }),
  stopSession: (id: string) => request<void>(`/api/sessions/${id}`, { method: 'DELETE' }),
  getSessionConfig: (id: string) => request<any>(`/api/sessions/${id}/config`),

  // Settings
  getSettings: () => request<Settings>('/api/settings'),
  updateSettings: (updates: Partial<Settings>) =>
    request<Settings>('/api/settings', {
      method: 'PUT',
      body: JSON.stringify(updates),
    }),
};

export function connectEventWebSocket(onEvent: (event: AppEvent) => void): WebSocket {
  const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
  const host = window.location.host;
  const wsUrl = `${protocol}//${host}/ws/events`;
  const socket = new WebSocket(wsUrl);

  socket.onmessage = (event) => {
    try {
      const appEvent = JSON.parse(event.data) as AppEvent;
      onEvent(appEvent);
    } catch (e) {
      console.error('Failed to parse WebSocket event:', e);
    }
  };

  return socket;
}
