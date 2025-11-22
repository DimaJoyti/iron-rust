/**
 * Iron Framework - Enhanced LiveReload Client
 *
 * Features:
 * - WebSocket connection with auto-reconnect
 * - Build status indicator
 * - Error overlay display
 * - Smooth transitions and animations
 * - Keyboard shortcuts (ESC to close, R to reload)
 * - Mobile-friendly touch handling
 * - Accessibility support
 */
(function() {
    'use strict';

    const WEBSOCKET_URL = 'ws://localhost:3001';
    const MAX_RECONNECT_DELAY = 30000; // 30 seconds
    const INITIAL_RECONNECT_DELAY = 1000; // 1 second
    const BACKOFF_MULTIPLIER = 1.5;
    const RELOAD_TRANSITION_DELAY = 300; // ms

    let ws = null;
    let reconnectDelay = INITIAL_RECONNECT_DELAY;
    let reconnectTimer = null;
    let isReloading = false;
    let buildStatus = null;
    let errorOverlay = null;

    /**
     * Log message with Iron prefix
     */
    function log(message, level = 'info') {
        const prefix = '⚡ [Iron]';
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
     * Create build status indicator
     */
    function createStatusIndicator() {
        if (buildStatus) {
            return buildStatus;
        }

        const statusDiv = document.createElement('div');
        statusDiv.className = 'build-status';
        statusDiv.setAttribute('role', 'status');
        statusDiv.setAttribute('aria-live', 'polite');

        statusDiv.innerHTML = `
            <span class="status-indicator"></span>
            <span class="status-text">Ready</span>
        `;

        document.body.appendChild(statusDiv);
        buildStatus = statusDiv;

        // Click to show error overlay if in error state
        statusDiv.addEventListener('click', function() {
            if (statusDiv.classList.contains('error') && errorOverlay) {
                showErrorOverlay();
            }
        });

        return statusDiv;
    }

    /**
     * Update build status
     */
    function updateStatus(state, text) {
        const status = createStatusIndicator();
        const indicator = status.querySelector('.status-indicator');
        const textEl = status.querySelector('.status-text');

        // Remove all state classes
        status.classList.remove('building', 'success', 'error');
        indicator.classList.remove('building');

        // Add new state
        if (state) {
            status.classList.add(state);
            if (state === 'building') {
                indicator.classList.add('building');
            }
        }

        // Update text
        if (textEl && text) {
            textEl.textContent = text;
            status.setAttribute('aria-label', text);
        }
    }

    /**
     * Show error overlay
     */
    function showErrorOverlay() {
        if (errorOverlay && !document.getElementById('iron-error-overlay')) {
            const container = document.createElement('div');
            container.innerHTML = errorOverlay;
            document.body.appendChild(container.firstElementChild);

            // Setup keyboard shortcuts
            document.addEventListener('keydown', handleOverlayKeyboard);

            // Focus management for accessibility
            const overlay = document.getElementById('iron-error-overlay');
            if (overlay) {
                overlay.setAttribute('role', 'dialog');
                overlay.setAttribute('aria-modal', 'true');
                overlay.setAttribute('aria-labelledby', 'error-title');

                const closeBtn = overlay.querySelector('.error-close');
                if (closeBtn) {
                    closeBtn.focus();
                }
            }
        }
    }

    /**
     * Hide error overlay
     */
    function hideErrorOverlay() {
        const overlay = document.getElementById('iron-error-overlay');
        if (overlay) {
            overlay.style.opacity = '0';
            setTimeout(function() {
                overlay.remove();
                document.removeEventListener('keydown', handleOverlayKeyboard);
            }, 200);
        }
        errorOverlay = null;
    }

    /**
     * Handle keyboard shortcuts for overlay
     */
    function handleOverlayKeyboard(e) {
        if (e.key === 'Escape' || e.key === 'Esc') {
            e.preventDefault();
            hideErrorOverlay();
        } else if (e.key === 'r' || e.key === 'R') {
            if (e.ctrlKey || e.metaKey) {
                // Let native reload happen
                return;
            }
            e.preventDefault();
            reloadPage();
        }
    }

    /**
     * Reload page with smooth transition
     */
    function reloadPage() {
        if (isReloading) {
            return;
        }

        isReloading = true;
        log('Reloading page...');

        // Add fade-out effect
        document.body.style.transition = 'opacity 0.2s ease-out';
        document.body.style.opacity = '0';

        setTimeout(function() {
            window.location.reload();
        }, RELOAD_TRANSITION_DELAY);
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
                log('Connected to development server');
                reconnectDelay = INITIAL_RECONNECT_DELAY;
                updateStatus('success', 'Connected');

                // Clear any error overlay from previous session
                hideErrorOverlay();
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
                updateStatus('error', 'Connection Error');
            };

            ws.onclose = function(event) {
                if (!isReloading) {
                    log('Connection closed. Reconnecting...');
                    updateStatus('error', 'Disconnected');
                    scheduleReconnect();
                }
            };

        } catch (err) {
            log('Failed to create WebSocket: ' + err.message, 'error');
            updateStatus('error', 'Connection Failed');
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

            case 'building':
                handleBuilding(message);
                break;

            case 'buildsuccess':
                handleBuildSuccess(message);
                break;

            case 'builderror':
                handleBuildError(message);
                break;

            case 'hotupdate':
                handleHotUpdate(message);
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
     * Handle build started message
     */
    function handleBuilding(message) {
        log('Building...');
        updateStatus('building', 'Building...');
        hideErrorOverlay();
    }

    /**
     * Handle build success message
     */
    function handleBuildSuccess(message) {
        log('Build successful, reloading...');
        updateStatus('success', 'Build Success');

        // Smooth reload after short delay
        setTimeout(function() {
            reloadPage();
        }, 300);
    }

    /**
     * Handle build error message
     */
    function handleBuildError(message) {
        log('Build failed: ' + (message.error || 'Unknown error'), 'error');
        updateStatus('error', 'Build Failed');

        // Store error overlay HTML
        if (message.overlay) {
            errorOverlay = message.overlay;
            showErrorOverlay();
        }
    }

    /**
     * Handle hot module update (future feature)
     */
    function handleHotUpdate(message) {
        log('Hot update available: ' + (message.module || 'unknown'));

        // For now, just reload
        // Future: implement actual HMR
        setTimeout(function() {
            reloadPage();
        }, 100);
    }

    /**
     * Handle reload message
     */
    function handleReload(message) {
        if (isReloading) {
            return;
        }

        const reason = message.reason || 'file changed';
        const path = message.path || 'unknown file';

        log('Reloading: ' + path + ' (' + reason + ')');

        reloadPage();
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
            updateStatus('building', 'Reconnecting...');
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
        if (buildStatus) {
            buildStatus.remove();
        }
        hideErrorOverlay();
    }

    /**
     * Setup global keyboard shortcuts
     */
    function setupKeyboardShortcuts() {
        document.addEventListener('keydown', function(e) {
            // Ctrl/Cmd + Shift + R - Force reload
            if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key === 'R') {
                e.preventDefault();
                reloadPage();
            }
        });
    }

    /**
     * Handle visibility change (tab switching)
     */
    function handleVisibilityChange() {
        if (!document.hidden && ws && ws.readyState !== WebSocket.OPEN) {
            // Tab became visible and connection is dead, try to reconnect
            log('Tab visible, checking connection...');
            connect();
        }
    }

    /**
     * Initialize client
     */
    function init() {
        log('Initializing Iron LiveReload client');

        // Create status indicator
        createStatusIndicator();

        // Setup keyboard shortcuts
        setupKeyboardShortcuts();

        // Handle visibility changes
        document.addEventListener('visibilitychange', handleVisibilityChange);

        // Connect to server
        connect();

        // Cleanup on page unload
        window.addEventListener('beforeunload', cleanup);

        // Expose reload function globally for testing
        window.__ironReload = reloadPage;
    }

    // Initialize when DOM is ready
    if (document.readyState === 'loading') {
        document.addEventListener('DOMContentLoaded', init);
    } else {
        init();
    }

})();
