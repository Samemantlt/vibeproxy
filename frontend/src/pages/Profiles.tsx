import React, { useContext, useEffect, useState } from 'react';
import { observer } from 'mobx-react-lite';
import { RootStoreContext } from '../stores/RootStore';

export const Profiles: React.FC<{ setActiveTab: (tab: string) => void }> = observer(({ setActiveTab }) => {
  const store = useContext(RootStoreContext);
  const { profileStore, subscriptionStore } = store;
  
  const [selectedSubId, setSelectedSubId] = useState<string>('all');

  useEffect(() => {
    profileStore.fetchAll();
    subscriptionStore.fetchAll();
  }, [profileStore, subscriptionStore]);

  const filteredProfiles = selectedSubId === 'all'
    ? profileStore.profiles
    : profileStore.profiles.filter(p => p.subscription_id === selectedSubId);

  const handleSelectAll = (e: React.ChangeEvent<HTMLInputElement>) => {
    if (e.target.checked) {
      // Add all currently filtered profiles to selection (if not already there)
      filteredProfiles.forEach(p => {
        if (!profileStore.selectedProfileIds.includes(p.id)) {
          profileStore.toggleProfileSelection(p.id);
        }
      });
    } else {
      // Remove all currently filtered profiles from selection
      filteredProfiles.forEach(p => {
        if (profileStore.selectedProfileIds.includes(p.id)) {
          profileStore.toggleProfileSelection(p.id);
        }
      });
    }
  };

  const isAllSelected = filteredProfiles.length > 0 && 
    filteredProfiles.every(p => profileStore.selectedProfileIds.includes(p.id));

  const handleStartSession = () => {
    // Navigate to sessions page, which will open the start wizard automatically if we have profiles selected
    setActiveTab('sessions');
  };

  return (
    <div className="main-content">
      <div className="page-header">
        <div className="page-title-group">
          <h1>Proxy Profiles</h1>
          <p>View, filter, and select downloaded VLESS endpoints.</p>
        </div>
        <div style={{ display: 'flex', gap: '12px', alignItems: 'center' }}>
          <label className="form-label" style={{ marginBottom: 0, whiteSpace: 'nowrap' }}>Filter by Subscription:</label>
          <select
            className="form-select"
            style={{ width: '200px', padding: '8px 12px' }}
            value={selectedSubId}
            onChange={(e) => setSelectedSubId(e.target.value)}
          >
            <option value="all">All Subscriptions</option>
            {subscriptionStore.subscriptions.map(sub => (
              <option key={sub.id} value={sub.id}>{sub.name}</option>
            ))}
          </select>
        </div>
      </div>

      {profileStore.selectedProfileIds.length > 0 && (
        <div className="panel" style={{ borderLeft: '4px solid var(--accent-primary)', padding: '16px 24px', display: 'flex', justifyContent: 'space-between', alignItems: 'center', background: 'rgba(139, 92, 246, 0.05)' }}>
          <div>
            <span style={{ fontWeight: 600, color: 'var(--text-primary)' }}>
              {profileStore.selectedProfileIds.length} profiles selected
            </span>
            <span style={{ color: 'var(--text-secondary)', marginLeft: '8px', fontSize: '0.9rem' }}>
              (ordered chain: {profileStore.selectedProfileIds.map((id, index) => {
                const p = profileStore.profiles.find(item => item.id === id);
                return `${index + 1}. ${p?.name || 'Unnamed'}`;
              }).join(' → ')})
            </span>
          </div>
          <div style={{ display: 'flex', gap: '8px' }}>
            <button className="btn btn-secondary" onClick={() => profileStore.clearSelection()}>
              Clear
            </button>
            <button className="btn btn-primary" onClick={handleStartSession}>
              Configure Session
            </button>
          </div>
        </div>
      )}

      <div className="panel">
        <div className="panel-header">
          <h2 className="panel-title">
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-globe"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></svg>
            Available Profiles ({filteredProfiles.length})
          </h2>
          {profileStore.loading && <span className="badge badge-info">Loading...</span>}
        </div>

        {filteredProfiles.length === 0 ? (
          <div style={{ textAlign: 'center', padding: '40px 0', color: 'var(--text-secondary)' }}>
            No profiles found. Either fetch/refresh a subscription or choose a different filter.
          </div>
        ) : (
          <table className="data-table">
            <thead>
              <tr>
                <th style={{ width: '40px' }}>
                  <input
                    type="checkbox"
                    checked={isAllSelected}
                    onChange={handleSelectAll}
                    style={{ cursor: 'pointer' }}
                  />
                </th>
                <th>Name / Remark</th>
                <th>Server Address</th>
                <th>Port</th>
                <th>Network</th>
                <th>TLS</th>
                <th>SNI</th>
                <th style={{ textAlign: 'right' }}>Actions</th>
              </tr>
            </thead>
            <tbody>
              {filteredProfiles.map((profile) => {
                const isSelected = profileStore.selectedProfileIds.includes(profile.id);
                return (
                  <tr key={profile.id} className={isSelected ? 'selected-row' : ''} style={isSelected ? { backgroundColor: 'rgba(139, 92, 246, 0.05)' } : {}}>
                    <td>
                      <input
                        type="checkbox"
                        checked={isSelected}
                        onChange={() => profileStore.toggleProfileSelection(profile.id)}
                        style={{ cursor: 'pointer' }}
                      />
                    </td>
                    <td style={{ fontWeight: 600 }}>{profile.name || 'Unnamed'}</td>
                    <td>{profile.address}</td>
                    <td style={{ fontFamily: 'var(--font-mono)' }}>{profile.port}</td>
                    <td>
                      <span className="badge badge-info">
                        {profile.network || 'tcp'}
                      </span>
                    </td>
                    <td>
                      <span className={`badge ${profile.tls ? 'badge-success' : 'badge-warning'}`}>
                        {profile.tls ? 'TLS' : 'None'}
                      </span>
                    </td>
                    <td style={{ color: 'var(--text-muted)', fontSize: '0.85rem' }}>{profile.sni || '-'}</td>
                    <td style={{ textAlign: 'right' }}>
                      <button
                        className="btn btn-danger btn-icon"
                        title="Delete profile"
                        onClick={() => {
                          if (confirm(`Delete profile "${profile.name}"?`)) {
                            profileStore.deleteProfile(profile.id);
                          }
                        }}
                      >
                        <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-trash-2"><path d="M3 6h18"/><path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6"/><path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2"/><line x1="10" x2="10" y1="11" y2="17"/><line x1="14" x2="14" y1="11" y2="17"/></svg>
                      </button>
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
