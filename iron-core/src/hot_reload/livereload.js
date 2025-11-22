/**
 * LiveReload WebSocket Client
 *
 * Automatically reloads the page when the server sends reload messages.
 * Handles connection failures with exponential backoff and auto-reconnect.
 */
(function() {
    'use strict';

    const WEBSOCKET_URL = 'ws://localhost:3001';
    const MAX_RECONNECT_DELAY = 30000; // 30 seconds
    const INITIAL_RECONNECT_DELAY = 1000; // 1 second
    const BACKOFF_MULTIPLIER = 1.5;

    let ws = null;
    let reconnectDelay = INITIAL_RECONNECT_DELAY;
    let reconnectTimer = null;
    let isReloading = false;

    /**
     * Log message with LiveReload prefix
     */
    function log(message, level = 'info') {
        const prefix = '🔄 [LiveReload]';
        const styles = 'color: #10b981; font-weight: bold;';

        switch (level) {
            case 'error':
                console.error(prefix, message);
                break;
            case 'warn':
                console.warn(prefix, message);
                break;
            default:
                console.log('%c' + prefix, styles, message);
        }
    }

    /**
     * Connect to LiveReload WebSocket server
     */
    function connect() {
        // Prevent multiple connection attempts
        if (ws && ws.readyState === WebSocket.CONNECTING) {
            return;
        }

        try {
            ws = new WebSocket(WEBSOCKET_URL);

            ws.onopen = function() {
                log('Connected to server');
                reconnectDelay = INITIAL_RECONNECT_DELAY; // Reset backoff
            };

            ws.onmessage = function(event) {
                try {
                    const message = JSON.parse(event.data);
                    handleMessage(message);
                } catch (err) {
                    log('Failed to parse message: ' + err.message, 'error');
                }
            };

            ws.onerror = function(error) {
                log('WebSocket error occurred', 'error');
            };

            ws.onclose = function(event) {
                if (!isReloading) {
                    log('Connection closed. Reconnecting...');
                    scheduleReconnect();
                }
            };

        } catch (err) {
            log('Failed to create WebSocket: ' + err.message, 'error');
            scheduleReconnect();
        }
    }

    /**
     * Handle incoming WebSocket messages
     */
    function handleMessage(message) {
        switch (message.type) {
            case 'reload':
                handleReload(message);
                break;

            case 'ping':
                sendPong();
                break;

            case 'connected':
                log('Client ID: ' + message.client_id);
                break;

            default:
                log('Unknown message type: ' + message.type, 'warn');
        }
    }

    /**
     * Handle reload message
     */
    function handleReload(message) {
        if (isReloading) {
            return; // Already reloading
        }

        isReloading = true;

        const reason = message.reason || 'unknown';
        const path = message.path || 'unknown file';

        log('Reloading: ' + path + ' (' + reason + ')');

        // Give a tiny delay to ensure log is visible
        setTimeout(function() {
            window.location.reload();
        }, 100);
    }

    /**
     * Send pong response to server
     */
    function sendPong() {
        if (ws && ws.readyState === WebSocket.OPEN) {
            ws.send(JSON.stringify({ type: 'pong' }));
        }
    }

    /**
     * Schedule reconnection with exponential backoff
     */
    function scheduleReconnect() {
        if (reconnectTimer) {
            clearTimeout(reconnectTimer);
        }

        reconnectTimer = setTimeout(function() {
            log('Attempting to reconnect...');
            connect();

            // Increase delay for next attempt (exponential backoff)
            reconnectDelay = Math.min(
                reconnectDelay * BACKOFF_MULTIPLIER,
                MAX_RECONNECT_DELAY
            );
        }, reconnectDelay);
    }

    /**
     * Cleanup on page unload
     */
    function cleanup() {
        if (reconnectTimer) {
            clearTimeout(reconnectTimer);
        }
        if (ws) {
            ws.close();
        }
    }

    // Initialize
    log('Initializing LiveReload client');
    connect();

    // Cleanup on page unload
    window.addEventListener('beforeunload', cleanup);

})();
