import React, { useState, useContext, useEffect } from 'react';
import { observer } from 'mobx-react-lite';
import { RootStoreContext } from '../stores/RootStore';

export const Subscriptions: React.FC = observer(() => {
  const store = useContext(RootStoreContext);
  const { subscriptionStore } = store;

  const [name, setName] = useState('');
  const [url, setUrl] = useState('');

  useEffect(() => {
    subscriptionStore.fetchAll();
  }, [subscriptionStore]);

  const handleSubmit = (e: React.FormEvent) => {
    e.preventDefault();
    if (!name.trim() || !url.trim()) return;
    subscriptionStore.add(name, url);
    setName('');
    setUrl('');
  };

  const formatDate = (timestamp: number | null) => {
    if (!timestamp) return 'Never';
    return new Date(timestamp * 1000).toLocaleString();
  };

  return (
    <div className="main-content">
      <div className="page-header">
        <div className="page-title-group">
          <h1>Subscriptions</h1>
          <p>Import and refresh VLESS configurations from subscription links.</p>
        </div>
      </div>

      <div className="panel">
        <div className="panel-header">
          <h2 className="panel-title">
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-plus-circle"><circle cx="12" cy="12" r="10"/><path d="M8 12h8"/><path d="M12 8v8"/></svg>
            Add Subscription Link
          </h2>
        </div>
        <form onSubmit={handleSubmit} style={{ display: 'grid', gridTemplateColumns: '1fr 2fr auto', gap: '16px', alignItems: 'end' }}>
          <div className="form-group" style={{ marginBottom: 0 }}>
            <label className="form-label">Subscription Name</label>
            <input
              type="text"
              className="form-input"
              placeholder="e.g. Hong Kong VLESS"
              value={name}
              onChange={(e) => setName(e.target.value)}
              required
            />
          </div>
          <div className="form-group" style={{ marginBottom: 0 }}>
            <label className="form-label">Subscription URL</label>
            <input
              type="url"
              className="form-input"
              placeholder="https://example.com/sub/vless-payload"
              value={url}
              onChange={(e) => setUrl(e.target.value)}
              required
            />
          </div>
          <button type="submit" className="btn btn-primary" style={{ height: '45px' }}>
            Add & Fetch
          </button>
        </form>
      </div>

      <div className="panel">
        <div className="panel-header">
          <h2 className="panel-title">
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-rss"><path d="M4 11a9 9 0 0 1 9 9"/><path d="M4 4a16 16 0 0 1 16 16"/><circle cx="5" cy="19" r="1"/></svg>
            Configured Subscriptions
          </h2>
          {subscriptionStore.loading && <span className="badge badge-info">Loading...</span>}
        </div>

        {subscriptionStore.subscriptions.length === 0 ? (
          <div style={{ textAlign: 'center', padding: '40px 0', color: 'var(--text-secondary)' }}>
            No subscriptions configured. Add one above to get started!
          </div>
        ) : (
          <table className="data-table">
            <thead>
              <tr>
                <th>Name</th>
                <th>URL</th>
                <th>Endpoints</th>
                <th>Last Fetched</th>
                <th style={{ textAlign: 'right' }}>Actions</th>
              </tr>
            </thead>
            <tbody>
              {subscriptionStore.subscriptions.map((sub) => {
                const isRefreshing = subscriptionStore.refreshing[sub.id];
                return (
                  <tr key={sub.id}>
                    <td style={{ fontWeight: 600 }}>{sub.name}</td>
                    <td style={{ color: 'var(--text-muted)', fontSize: '0.85rem', maxWidth: '300px', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                      {sub.url}
                    </td>
                    <td>
                      <span className="badge badge-success">
                        {sub.profile_count} profiles
                      </span>
                    </td>
                    <td>{formatDate(sub.last_fetched_at)}</td>
                    <td style={{ textAlign: 'right' }}>
                      <div style={{ display: 'inline-flex', gap: '8px', justifyContent: 'flex-end' }}>
                        <button
                          className="btn btn-secondary"
                          style={{ padding: '6px 12px', fontSize: '0.8rem' }}
                          onClick={() => subscriptionStore.refresh(sub.id)}
                          disabled={isRefreshing}
                        >
                          {isRefreshing ? 'Refreshing...' : 'Refresh'}
                        </button>
                        <button
                          className="btn btn-danger"
                          style={{ padding: '6px 12px', fontSize: '0.8rem' }}
                          onClick={() => {
                            if (confirm(`Are you sure you want to delete "${sub.name}"? All downloaded profiles will be deleted.`)) {
                              subscriptionStore.delete(sub.id);
                            }
                          }}
                        >
                          Delete
                        </button>
                      </div>
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </div>
    </div>
  );
});
