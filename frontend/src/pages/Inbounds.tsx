import React, { useContext, useEffect, useState } from 'react';
import { observer } from 'mobx-react-lite';
import { RootStoreContext } from '../stores/RootStore';
import { Inbound } from '../api/client';

export const Inbounds: React.FC = observer(() => {
  const store = useContext(RootStoreContext);
  const { inboundStore } = store;

  // Form states
  const [editingInbound, setEditingInbound] = useState<Inbound | null>(null);
  const [label, setLabel] = useState('');
  const [protocol, setProtocol] = useState('socks');
  const [bind, setBind] = useState('127.0.0.1');
  const [port, setPort] = useState(1080);

  useEffect(() => {
    inboundStore.fetchAll();
  }, [inboundStore]);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    if (port <= 0 || port > 65535) {
      store.addNotification('error', 'Port must be between 1 and 65535');
      return;
    }

    if (editingInbound) {
      await inboundStore.update(editingInbound.id, {
        label: label.trim() || null,
        protocol,
        bind,
        port
      });
      setEditingInbound(null);
    } else {
      await inboundStore.create(label.trim() || null, protocol, bind, port);
    }

    // Reset form
    setLabel('');
    setProtocol('socks');
    setBind('127.0.0.1');
    setPort(1080);
  };

  const handleStartEdit = (inbound: Inbound) => {
    setEditingInbound(inbound);
    setLabel(inbound.label || '');
    setProtocol(inbound.protocol);
    setBind(inbound.bind);
    setPort(inbound.port);
  };

  const handleCancelEdit = () => {
    setEditingInbound(null);
    setLabel('');
    setProtocol('socks');
    setBind('127.0.0.1');
    setPort(1080);
  };

  return (
    <div className="main-content">
      <div className="page-header">
        <div className="page-title-group">
          <h1>Local Inbound Endpoints</h1>
          <p>Define local ports (SOCKS5 / HTTP) that will accept connections and route them via proxy sessions.</p>
        </div>
      </div>

      <div className="panel">
        <div className="panel-header">
          <h2 className="panel-title">
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-settings-2"><path d="M20 7h-9"/><path d="M14 17H5"/><circle cx="17" cy="17" r="3"/><circle cx="7" cy="7" r="3"/></svg>
            {editingInbound ? 'Edit Inbound Endpoint' : 'Create Inbound Endpoint'}
          </h2>
          {editingInbound && (
            <button className="btn btn-secondary" style={{ padding: '4px 10px', fontSize: '0.75rem' }} onClick={handleCancelEdit}>
              Cancel Edit
            </button>
          )}
        </div>
        <form onSubmit={handleSubmit} style={{ display: 'grid', gridTemplateColumns: '1.5fr 1fr 1fr 1fr auto', gap: '16px', alignItems: 'end' }}>
          <div className="form-group" style={{ marginBottom: 0 }}>
            <label className="form-label">Friendly Label (optional)</label>
            <input
              type="text"
              className="form-input"
              placeholder="e.g. Default SOCKS"
              value={label}
              onChange={(e) => setLabel(e.target.value)}
            />
          </div>
          <div className="form-group" style={{ marginBottom: 0 }}>
            <label className="form-label">Protocol</label>
            <select
              className="form-select"
              value={protocol}
              onChange={(e) => setProtocol(e.target.value)}
            >
              <option value="socks">SOCKS5</option>
              <option value="http">HTTP</option>
            </select>
          </div>
          <div className="form-group" style={{ marginBottom: 0 }}>
            <label className="form-label">Bind Address</label>
            <input
              type="text"
              className="form-input"
              placeholder="127.0.0.1"
              value={bind}
              onChange={(e) => setBind(e.target.value)}
              required
            />
          </div>
          <div className="form-group" style={{ marginBottom: 0 }}>
            <label className="form-label">Port</label>
            <input
              type="number"
              className="form-input"
              value={port}
              onChange={(e) => setPort(parseInt(e.target.value) || 0)}
              min="1"
              max="65535"
              required
            />
          </div>
          <button type="submit" className="btn btn-primary" style={{ height: '45px' }}>
            {editingInbound ? 'Save' : 'Create'}
          </button>
        </form>
      </div>

      <div className="panel">
        <div className="panel-header">
          <h2 className="panel-title">
            <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" className="lucide lucide-list"><line x1="8" x2="21" y1="6" y2="6"/><line x1="8" x2="21" y1="12" y2="12"/><line x1="8" x2="21" y1="18" y2="18"/><line x1="3" x2="3.01" y1="6" y2="6"/><line x1="3" x2="3.01" y1="12" y2="12"/><line x1="3" x2="3.01" y1="18" y2="18"/></svg>
            Active Inbounds ({inboundStore.inbounds.length})
          </h2>
          {inboundStore.loading && <span className="badge badge-info">Loading...</span>}
        </div>

        {inboundStore.inbounds.length === 0 ? (
          <div style={{ textAlign: 'center', padding: '40px 0', color: 'var(--text-secondary)' }}>
            No inbound endpoints configured. Create one above!
          </div>
        ) : (
          <table className="data-table">
            <thead>
              <tr>
                <th>Label</th>
                <th>Protocol</th>
                <th>Listen Address</th>
                <th>Port</th>
                <th>Usage Selection</th>
                <th style={{ textAlign: 'right' }}>Actions</th>
              </tr>
            </thead>
            <tbody>
              {inboundStore.inbounds.map((inbound) => {
                const isSelected = inboundStore.selectedInboundIds.includes(inbound.id);
                return (
                  <tr key={inbound.id}>
                    <td style={{ fontWeight: 600 }}>{inbound.label || <span style={{ color: 'var(--text-muted)', fontWeight: 400 }}>No label</span>}</td>
                    <td>
                      <span className="badge badge-info" style={{ textTransform: 'uppercase' }}>
                        {inbound.protocol}
                      </span>
                    </td>
                    <td>{inbound.bind}</td>
                    <td style={{ fontFamily: 'var(--font-mono)' }}>{inbound.port}</td>
                    <td>
                      <button
                        className={`btn ${isSelected ? 'btn-primary' : 'btn-secondary'}`}
                        style={{ padding: '4px 10px', fontSize: '0.75rem', borderRadius: '4px' }}
                        onClick={() => inboundStore.toggleInboundSelection(inbound.id)}
                      >
                        {isSelected ? '✓ Selected for Session' : 'Select for Session'}
                      </button>
                    </td>
                    <td style={{ textAlign: 'right' }}>
                      <div style={{ display: 'inline-flex', gap: '8px', justifyContent: 'flex-end' }}>
                        <button
                          className="btn btn-secondary"
                          style={{ padding: '6px 12px', fontSize: '0.8rem' }}
                          onClick={() => handleStartEdit(inbound)}
                        >
                          Edit
                        </button>
                        <button
                          className="btn btn-danger"
                          style={{ padding: '6px 12px', fontSize: '0.8rem' }}
                          onClick={() => {
                            if (confirm(`Delete inbound on port ${inbound.port}?`)) {
                              inboundStore.delete(inbound.id);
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
