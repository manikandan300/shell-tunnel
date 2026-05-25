import { useEffect, useRef, useState } from 'react';

export default function App() {
  const [clients, setClients] = useState([]);
  const [loading, setLoading] = useState(false);
  const [selectedClient, setSelectedClient] = useState(null);
  const [socket, setSocket] = useState(null);
  const [terminal, setTerminal] = useState('');
  const [command, setCommand] = useState('');
  const [status, setStatus] = useState('idle');
  const terminalRef = useRef(null);

  useEffect(() => {
    refreshClients();
  }, []);

  useEffect(() => {
    if (!terminalRef.current) return;
    terminalRef.current.scrollTop = terminalRef.current.scrollHeight;
  }, [terminal]);

  const refreshClients = async () => {
    setLoading(true);
    try {
      const response = await fetch('/api/clients');
      const data = await response.json();
      setClients(data);
    } catch (error) {
      console.error('Failed to fetch clients', error);
      setTerminal((prev) => prev + '\nFailed to fetch clients.');
    } finally {
      setLoading(false);
    }
  };

  const connectClient = (client) => {
    if (socket) {
      socket.close();
    }

    const wsUrl = `${window.location.protocol === 'https:' ? 'wss' : 'ws'}://${window.location.host}/ws/ssh/${client.id}`;
    setSelectedClient(client);
    setTerminal((prev) => prev + `\nConnecting to client ${client.id}...\n`);
    setStatus('connecting');

    const ws = new WebSocket(wsUrl);
    ws.binaryType = 'arraybuffer';

    ws.onopen = () => {
      setStatus('connected');
      setTerminal((prev) => prev + 'Connected. Type commands below and press Send.\n');
    };

    ws.onmessage = async (event) => {
      let data;
      if (event.data instanceof ArrayBuffer) {
        const decoder = new TextDecoder();
        data = decoder.decode(event.data);
      } else if (event.data instanceof Blob) {
        const buffer = await event.data.arrayBuffer();
        const decoder = new TextDecoder();
        data = decoder.decode(buffer);
      } else {
        data = event.data;
      }
      setTerminal((prev) => prev + data);
    };

    ws.onclose = () => {
      setStatus('closed');
      setSocket(null);
      setTerminal((prev) => prev + '\nConnection closed. Refresh client list to reconnect.\n');
    };

    ws.onerror = () => {
      setStatus('error');
      setTerminal((prev) => prev + '\nWebSocket error occurred.\n');
    };

    setSocket(ws);
  };

  const sendCommand = async (event) => {
    event.preventDefault();
    if (!socket || socket.readyState !== WebSocket.OPEN) {
      setTerminal((prev) => prev + '\nSocket is not open.\n');
      return;
    }

    if (!command.trim()) {
      return;
    }

    const payload = new TextEncoder().encode(command + '\n');
    socket.send(payload);
    setTerminal((prev) => prev + `> ${command}\n`);
    setCommand('');
  };

  const sendCtrlC = () => {
    if (!socket || socket.readyState !== WebSocket.OPEN) {
      setTerminal((prev) => prev + '\nSocket is not open.\n');
      return;
    }

    socket.send(new Uint8Array([3]));
    setTerminal((prev) => prev + '^C\n');
  };

  const handleInputKeyDown = (event) => {
    if (event.ctrlKey && event.key.toLowerCase() === 'c') {
      event.preventDefault();
      if (status === 'connected') {
        sendCtrlC();
      }
    }
  };

  return (
    <div>
      <h1>Reverse Proxy Dashboard</h1>

      <section className="panel">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
          <div>
            <h2 style={{ margin: '0 0 8px 0', color: '#e2e8f0' }}>Connected Clients</h2>
            <p style={{ margin: 0, color: '#94a3b8' }}>Select a client to start a remote session.</p>
          </div>
          <button onClick={refreshClients} disabled={loading}>
            {loading ? 'Refreshing…' : 'Refresh list'}
          </button>
        </div>

        <table className="clients-list">
          <thead>
            <tr>
              <th>Client ID</th>
              <th>Hostname</th>
              <th>Client IP</th>
              <th>Remote Addr</th>
              <th>Action</th>
            </tr>
          </thead>
          <tbody>
            {clients.length === 0 ? (
              <tr>
                <td colSpan="5" style={{ color: '#94a3b8' }}>
                  No clients connected.
                </td>
              </tr>
            ) : (
              clients.map((client) => (
                <tr key={client.id}>
                  <td>{client.id}</td>
                  <td>{client.hostname}</td>
                  <td>{client.host_ip}</td>
                  <td>{client.remote_addr}</td>
                  <td>
                    <button onClick={() => connectClient(client)}>
                      Connect
                    </button>
                  </td>
                </tr>
              ))
            )}
          </tbody>
        </table>
      </section>

      <section className="panel">
        <div className="terminal-status">
          <span className={`status-dot ${status === 'connected' ? 'status-connected' : 'status-disconnected'}`} />
          <span>
            {status === 'connected'
              ? `Connected to ${selectedClient ? selectedClient.hostname : selectedClient?.id}`
              : status === 'connecting'
              ? 'Connecting…'
              : status === 'error'
              ? 'Connection error'
              : 'Disconnected'}
          </span>
        </div>

        <div ref={terminalRef} className="terminal">
          {terminal || 'Session output will appear here.'}
        </div>

        <form className="command-row" onSubmit={sendCommand}>
          <input
            value={command}
            onChange={(event) => setCommand(event.target.value)}
            onKeyDown={handleInputKeyDown}
            placeholder="Enter command or press Ctrl+C to cancel"
            disabled={status !== 'connected'}
          />
          <button type="submit" disabled={status !== 'connected'}>
            Send
          </button>
          <button type="button" onClick={sendCtrlC} disabled={status !== 'connected'}>
            Ctrl+C
          </button>
        </form>
      </section>

      <div className="footer">
        Tip: after connecting, run a simple command such as <code>uname -a</code> or <code>ls</code>.
      </div>
    </div>
  );
}
