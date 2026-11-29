// @license magnet:?xt=urn:btih:0b31508aeb0634b347b8270c7bee4d411b5d4109&dn=agpl-3.0.txt AGPL-v3-or-Later
/* SPDX-License-Identifier: AGPL-3.0-or-later */
/*
 * This file is part of Collective Toolbox, a database and document workspace and utilities.
 * Copyright (C) 2026 Collective Toolbox Developers
 * Contact: info@collectivetoolbox.com
 *
 * This program is free software: you can redistribute it and/or modify it under
 * the terms of the GNU Affero General Public License as published by the Free
 * Software Foundation, either version 3 of the License, or (at your option) any
 * later version.
 *
 * This program is distributed in the hope that it will be useful, but WITHOUT ANY
 * WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR
 * A PARTICULAR PURPOSE.  See the GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License along
 * with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

import * as ctoolbox from "./lib/ctoolbox/ctoolbox.js";
import {readMessage, uuidv4} from "./vendor/sync-message/index.js";
import {
    RTCPeerConnection,
    RTCSessionDescription,
    RTCIceCandidate
} from './vendor/worker-webrtc/worker.js';

self.RTCPeerConnection = RTCPeerConnection;
self.RTCSessionDescription = RTCSessionDescription;
self.RTCIceCandidate = RTCIceCandidate;
  
async function run() {
    await ctoolbox.default();
    postMessage( { type: 'ready' } );
}
run();

self.channel = null;

self.call_method = function (method, args) {
    const messageId = uuidv4();

    postMessage({ id: messageId, type: 'call', method: method, args: args });

    const message = readMessage(self.channel, messageId);

    return message;
};

self.log = function(...args) {
    postMessage({type: 'log', arguments: args});
}

self.onmessage = function (e) {
    const message = e.data;
    if (message.type === 'registerChannel') {
        self.channel = message.channel;
    } else if (message.type === 'callFromJs') {
        let result = ctoolbox[message.method](...message.args);
        if (result instanceof Promise) {
            result = '';
        }
        postMessage({ type: 'result', result: result });
    }
};

// @license-end
