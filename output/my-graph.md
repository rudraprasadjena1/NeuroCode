# NeuroCode — codebase graph export for LLM analysis

Root: `D:\github\QuantaChat`

33 files, 169 nodes, 184 call edges, 44 import edges.

## Files

- `flood/backfillkey.py` (python)
  imports: os, django.contrib.auth.models.User, django.contrib.auth.models, qcw.models.IdentityKey, qcw.models
- `flood/pqc/pqc_primitives.py` (python)
  defines: Dilithium.keygen, Dilithium.sign, Dilithium.verify, Kyber.decaps, Kyber.encaps, Kyber.keygen
  imports: kyber_py.kyber.Kyber512, kyber_py.kyber, dilithium_py.dilithium.Dilithium2, dilithium_py.dilithium
- `flood/pqc/protocol.py` (python)
  defines: derive_session_key, kyber_only_session, pq_fs_ake_session
  imports: hashlib.sha256, hashlib, .pqc_primitives
- `flood/qcw/__init__.py` (python)
- `flood/qcw/admin.py` (python)
  imports: django.contrib.admin, django.contrib, .models
- `flood/qcw/apps.py` (python)
  imports: django.apps.AppConfig, django.apps
- `flood/qcw/consumers.py` (python)
  defines: ChatConsumer.chat_message, ChatConsumer.connect, ChatConsumer.disconnect, ChatConsumer.get_other_user_id, ChatConsumer.get_user_from_session, ChatConsumer.get_user_from_token, ChatConsumer.receive, ChatConsumer.save_message, LobbyConsumer.broadcast_presence, LobbyConsumer.chat_message, LobbyConsumer.connect, LobbyConsumer.disconnect, LobbyConsumer.get_contact_ids, LobbyConsumer.get_other_user_id, LobbyConsumer.get_user_from_token, LobbyConsumer.presence_update, LobbyConsumer.receive, LobbyConsumer.renegotiate_notify, LobbyConsumer.save_message
  imports: channels.generic.websocket.AsyncWebsocketConsumer, channels.generic.websocket, channels.db.database_sync_to_async, channels.db, urllib.parse.parse_qs, urllib.parse, .models, json, logging, django.core.cache.cache, django.core.cache, django.contrib.auth.get_user_model, django.contrib.auth, django.contrib.auth.models.AnonymousUser, django.contrib.auth.models, django.contrib.sessions.backends.db.SessionStore, django.contrib.sessions.backends.db, django.contrib.auth.get_user_model, django.contrib.auth, django.contrib.auth.models.AnonymousUser, django.contrib.auth.models, django.db.models.Q, django.db.models, django.core.cache.cache, django.core.cache, django.contrib.auth.get_user_model, django.contrib.auth, django.contrib.auth.models.AnonymousUser, django.contrib.auth.models
- `flood/qcw/models.py` (python)
  defines: IdentityKey.__str__, Message.__str__, PreKey.__str__, Session.__str__
  imports: django.db.models, django.db, django.contrib.auth.models.User, django.contrib.auth.models
- `flood/qcw/routing.py` (python)
  imports: django.urls.re_path, django.urls, .consumers
- `flood/qcw/tests.py` (python)
  imports: django.test.TestCase, django.test
- `flood/qcw/urls.py` (python)
  imports: django.http.JsonResponse, django.http, django.urls.path, django.urls, .
- `flood/qcw/views.py` (python)
  defines: create_session, get_messages, get_session, get_user_keys, get_users, json_login_required, json_login_required.wrapper, login_user, logout_user, me, my_sessions, parse_json, register, upload_keys, ws_token
  imports: django.http.JsonResponse, django.http, django.contrib.auth.models.User, django.contrib.auth.models, django.contrib.auth.authenticate, django.contrib.auth.login, django.contrib.auth.logout, django.contrib.auth, django.views.decorators.csrf.csrf_exempt, django.views.decorators.csrf, django.views.decorators.http.require_http_methods, django.views.decorators.http, django_ratelimit.decorators.ratelimit, django_ratelimit.decorators, .models, json, functools.wraps, functools, django.db.models.Q, django.db.models, secrets, django.core.cache.cache, django.core.cache, django.db.models.Q, django.db.models
- `lumina/eslint.config.js` (javascript)
  imports: @eslint/js, globals, eslint-plugin-react-hooks, eslint-plugin-react-refresh, typescript-eslint, eslint/config
- `lumina/src/App.tsx` (tsx)
  defines: App, App.checkSession, App.handleLogin, App.handleLogout
  imports: react, ./components/Sidebar, ./components/ChatWindow, ./components/LoginPage, ./components/SignupPage, ./components/ContactsPage, ./components/BackupModal, ./types, ./utils/api, ./utils/archive, ./hooks/useWebSocket, ./hooks/useSession, ./hooks/useChatActions
- `lumina/src/components/BackupModal.tsx` (tsx)
  defines: BackupModal, BackupModal.handleExport, BackupModal.handleImport, BackupModal.tabStyle
  imports: react, ../utils/backup, ../utils/pqc
- `lumina/src/components/ChatWindow.tsx` (tsx)
  defines: ChatWindow, ChatWindow.handleSend, ChatWindow.scrollToBottom, MessageBubble, avatarColor
  imports: react, lucide-react, framer-motion, ../types
- `lumina/src/components/ContactsPage.tsx` (tsx)
  defines: ContactsPage, ContactsPage.loadUsers
  imports: react, ../utils/api
- `lumina/src/components/LoginPage.tsx` (tsx)
  defines: LoginPage, LoginPage.handleSubmit
  imports: react, framer-motion, ../types, lucide-react, ../utils/api, ../utils/pqc
- `lumina/src/components/Sidebar.tsx` (tsx)
  defines: ChatItem, Sidebar, avatarColor
  imports: react, lucide-react, framer-motion, ../types
- `lumina/src/components/SignupPage.tsx` (tsx)
  defines: SignupPage, SignupPage.handleSubmit
  imports: react, framer-motion, ../types, lucide-react, ../utils/api, ../utils/pqc
- `lumina/src/constants.ts` (typescript)
  imports: ./types
- `lumina/src/hooks/useChatActions.ts` (typescript)
  defines: useChatActions, useChatActions.handleChatSelect, useChatActions.handleSendMessage, useChatActions.handleSendMessage.sendWhenReady
  imports: react, react, ../types, ../utils/archive, ../utils/api, ../utils/pqc
- `lumina/src/hooks/useSession.ts` (typescript)
  defines: useSession, useSession.openChat, useSession.resetSession
  imports: react, react, ../types, ../utils/api, ../utils/pqc
- `lumina/src/hooks/useWebSocket.ts` (typescript)
  defines: useWebSocket, useWebSocket.connect
  imports: react, react, ../types, ../utils/api, ../utils/archive, ../utils/pqc
- `lumina/src/main.tsx` (tsx)
  imports: react, react-dom/client, ./App.tsx, ./index.css
- `lumina/src/types.ts` (typescript)
- `lumina/src/utils/api.ts` (typescript)
  defines: createSession, fetchAPI, getCSRFToken, getCurrentUser, getMessages, getMySessions, getSession, getUserKeys, getUsers, getWsToken, loginUser, logoutUser, registerUser, sendMessage, uploadKeys
- `lumina/src/utils/archive.ts` (typescript)
  defines: archiveMessage, clearArchive, decryptEntry, deleteArchivedSession, deriveStorageKey, encryptEntry, fromBase64, loadArchivedMessages, openDB, toBase64
- `lumina/src/utils/backup.ts` (typescript)
  defines: deriveBackupKey, downloadBackup, exportBackup, importBackup
  imports: ./archive, ./archive
- `lumina/src/utils/imageFallback.ts` (typescript)
  defines: toDataUrl
- `lumina/src/utils/pqc.ts` (typescript)
  defines: aesGcmDecrypt, aesGcmEncrypt, bytesToHex, decapsulate, decryptMessage, deleteRatchetState, deriveAESKeyFromSecret, encapsulate, encryptMessage, generateIdentityKeypair, hexToBytes, importMsgKey, initRatchetAsRecipient, initRatchetAsSender, kdfChainKey, kdfRootKey, loadKeypair, loadRatchetState, loadSharedSecret, randomBytes, ratchetDecrypt, ratchetEncrypt, saveKeypair, saveRatchetState, saveSharedSecret, signMessage, toBuffer, verifyMessage
  imports: @noble/post-quantum/ml-kem.js, @noble/post-quantum/ml-dsa.js
- `lumina/types.ts` (typescript)
- `lumina/vite.config.ts` (typescript)
  imports: vite, @vitejs/plugin-react, @tailwindcss/vite

## Calls (caller -> callee)

- `flood/pqc/pqc_primitives.py::Dilithium.keygen` -> `flood/pqc/pqc_primitives.py::Dilithium.keygen`
- `flood/pqc/pqc_primitives.py::Dilithium.sign` -> `flood/pqc/pqc_primitives.py::Dilithium.sign`
- `flood/pqc/pqc_primitives.py::Dilithium.verify` -> `flood/pqc/pqc_primitives.py::Dilithium.verify`
- `flood/pqc/pqc_primitives.py::Kyber.decaps` -> `flood/pqc/pqc_primitives.py::Kyber.decaps`
- `flood/pqc/pqc_primitives.py::Kyber.encaps` -> `flood/pqc/pqc_primitives.py::Kyber.encaps`
- `flood/pqc/pqc_primitives.py::Kyber.keygen` -> `flood/pqc/pqc_primitives.py::Kyber.keygen`
- `flood/pqc/protocol.py::kyber_only_session` -> `flood/pqc/pqc_primitives.py::Kyber.decaps`
- `flood/pqc/protocol.py::kyber_only_session` -> `flood/pqc/pqc_primitives.py::Kyber.encaps`
- `flood/pqc/protocol.py::kyber_only_session` -> `flood/pqc/protocol.py::derive_session_key`
- `flood/pqc/protocol.py::pq_fs_ake_session` -> `flood/pqc/pqc_primitives.py::Dilithium.sign`
- `flood/pqc/protocol.py::pq_fs_ake_session` -> `flood/pqc/pqc_primitives.py::Dilithium.verify`
- `flood/pqc/protocol.py::pq_fs_ake_session` -> `flood/pqc/pqc_primitives.py::Kyber.decaps`
- `flood/pqc/protocol.py::pq_fs_ake_session` -> `flood/pqc/pqc_primitives.py::Kyber.encaps`
- `flood/pqc/protocol.py::pq_fs_ake_session` -> `flood/pqc/protocol.py::derive_session_key`
- `flood/qcw/admin.py` -> `flood/qcw/views.py::register`
- `flood/qcw/consumers.py::ChatConsumer.connect` -> `flood/qcw/consumers.py::ChatConsumer.get_user_from_session`
- `flood/qcw/consumers.py::ChatConsumer.connect` -> `flood/qcw/consumers.py::ChatConsumer.get_user_from_token`
- `flood/qcw/consumers.py::ChatConsumer.receive` -> `flood/qcw/consumers.py::ChatConsumer.get_other_user_id`
- `flood/qcw/consumers.py::ChatConsumer.receive` -> `flood/qcw/consumers.py::ChatConsumer.save_message`
- `flood/qcw/consumers.py::LobbyConsumer.broadcast_presence` -> `flood/qcw/consumers.py::LobbyConsumer.get_contact_ids`
- `flood/qcw/consumers.py::LobbyConsumer.connect` -> `flood/qcw/consumers.py::LobbyConsumer.broadcast_presence`
- `flood/qcw/consumers.py::LobbyConsumer.connect` -> `flood/qcw/consumers.py::LobbyConsumer.get_user_from_token`
- `flood/qcw/consumers.py::LobbyConsumer.disconnect` -> `flood/qcw/consumers.py::LobbyConsumer.broadcast_presence`
- `flood/qcw/consumers.py::LobbyConsumer.receive` -> `flood/qcw/consumers.py::LobbyConsumer.get_other_user_id`
- `flood/qcw/consumers.py::LobbyConsumer.receive` -> `flood/qcw/consumers.py::LobbyConsumer.save_message`
- `flood/qcw/views.py::create_session` -> `flood/qcw/views.py::parse_json`
- `flood/qcw/views.py::login_user` -> `flood/qcw/views.py::parse_json`
- `flood/qcw/views.py::register` -> `flood/qcw/views.py::parse_json`
- `flood/qcw/views.py::upload_keys` -> `flood/qcw/views.py::parse_json`
- `lumina/src/App.tsx::App` -> `lumina/src/App.tsx::App.checkSession`
- `lumina/src/App.tsx::App` -> `lumina/src/hooks/useChatActions.ts::useChatActions`
- `lumina/src/App.tsx::App` -> `lumina/src/hooks/useSession.ts::useSession`
- `lumina/src/App.tsx::App` -> `lumina/src/hooks/useWebSocket.ts::useWebSocket`
- `lumina/src/App.tsx::App.checkSession` -> `lumina/src/utils/api.ts::getCurrentUser`
- `lumina/src/App.tsx::App.checkSession` -> `lumina/src/utils/api.ts::getMySessions`
- `lumina/src/App.tsx::App.handleLogout` -> `lumina/src/utils/api.ts::logoutUser`
- `lumina/src/App.tsx::App.handleLogout` -> `lumina/src/utils/archive.ts::clearArchive`
- `lumina/src/components/BackupModal.tsx::BackupModal` -> `lumina/src/components/BackupModal.tsx::BackupModal.tabStyle`
- `lumina/src/components/BackupModal.tsx::BackupModal.handleExport` -> `lumina/src/utils/backup.ts::downloadBackup`
- `lumina/src/components/BackupModal.tsx::BackupModal.handleExport` -> `lumina/src/utils/backup.ts::exportBackup`
- `lumina/src/components/BackupModal.tsx::BackupModal.handleExport` -> `lumina/src/utils/pqc.ts::loadKeypair`
- `lumina/src/components/BackupModal.tsx::BackupModal.handleImport` -> `lumina/src/utils/backup.ts::importBackup`
- `lumina/src/components/BackupModal.tsx::BackupModal.handleImport` -> `lumina/src/utils/pqc.ts::loadKeypair`
- `lumina/src/components/ChatWindow.tsx::ChatWindow` -> `lumina/src/components/ChatWindow.tsx::ChatWindow.handleSend`
- `lumina/src/components/ChatWindow.tsx::ChatWindow` -> `lumina/src/components/ChatWindow.tsx::ChatWindow.scrollToBottom`
- `lumina/src/components/ChatWindow.tsx::ChatWindow` -> `lumina/src/components/ChatWindow.tsx::avatarColor`
- `lumina/src/components/ContactsPage.tsx::ContactsPage` -> `lumina/src/components/ContactsPage.tsx::ContactsPage.loadUsers`
- `lumina/src/components/ContactsPage.tsx::ContactsPage.loadUsers` -> `lumina/src/utils/api.ts::getUsers`
- `lumina/src/components/LoginPage.tsx::LoginPage.handleSubmit` -> `lumina/src/utils/api.ts::loginUser`
- `lumina/src/components/LoginPage.tsx::LoginPage.handleSubmit` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/components/LoginPage.tsx::LoginPage.handleSubmit` -> `lumina/src/utils/pqc.ts::generateIdentityKeypair`
- `lumina/src/components/LoginPage.tsx::LoginPage.handleSubmit` -> `lumina/src/utils/pqc.ts::loadKeypair`
- `lumina/src/components/LoginPage.tsx::LoginPage.handleSubmit` -> `lumina/src/utils/pqc.ts::saveKeypair`
- `lumina/src/components/Sidebar.tsx::ChatItem` -> `lumina/src/components/Sidebar.tsx::avatarColor`
- `lumina/src/components/Sidebar.tsx::Sidebar` -> `lumina/src/components/Sidebar.tsx::avatarColor`
- `lumina/src/components/SignupPage.tsx::SignupPage.handleSubmit` -> `lumina/src/utils/api.ts::registerUser`
- `lumina/src/components/SignupPage.tsx::SignupPage.handleSubmit` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/components/SignupPage.tsx::SignupPage.handleSubmit` -> `lumina/src/utils/pqc.ts::generateIdentityKeypair`
- `lumina/src/components/SignupPage.tsx::SignupPage.handleSubmit` -> `lumina/src/utils/pqc.ts::saveKeypair`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleChatSelect` -> `lumina/src/utils/archive.ts::loadArchivedMessages`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleChatSelect` -> `lumina/src/utils/pqc.ts::loadKeypair`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage.sendWhenReady`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/api.ts::createSession`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/api.ts::getSession`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/api.ts::getUserKeys`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/archive.ts::archiveMessage`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/pqc.ts::encapsulate`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/pqc.ts::hexToBytes`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/pqc.ts::initRatchetAsSender`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/pqc.ts::loadKeypair`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/pqc.ts::loadRatchetState`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/pqc.ts::loadSharedSecret`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/pqc.ts::ratchetEncrypt`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/pqc.ts::saveSharedSecret`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage` -> `lumina/src/utils/pqc.ts::signMessage`
- `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage.sendWhenReady` -> `lumina/src/hooks/useChatActions.ts::useChatActions.handleSendMessage.sendWhenReady`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/api.ts::getSession`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/api.ts::getUserKeys`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/pqc.ts::decapsulate`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/pqc.ts::deleteRatchetState`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/pqc.ts::hexToBytes`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/pqc.ts::initRatchetAsRecipient`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/pqc.ts::loadKeypair`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/pqc.ts::loadRatchetState`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/pqc.ts::loadSharedSecret`
- `lumina/src/hooks/useSession.ts::useSession` -> `lumina/src/utils/pqc.ts::saveSharedSecret`
- `lumina/src/hooks/useSession.ts::useSession.openChat` -> `lumina/src/utils/api.ts::createSession`
- `lumina/src/hooks/useSession.ts::useSession.openChat` -> `lumina/src/utils/api.ts::getUserKeys`
- `lumina/src/hooks/useSession.ts::useSession.openChat` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/hooks/useSession.ts::useSession.openChat` -> `lumina/src/utils/pqc.ts::encapsulate`
- `lumina/src/hooks/useSession.ts::useSession.openChat` -> `lumina/src/utils/pqc.ts::hexToBytes`
- `lumina/src/hooks/useSession.ts::useSession.openChat` -> `lumina/src/utils/pqc.ts::initRatchetAsSender`
- `lumina/src/hooks/useSession.ts::useSession.openChat` -> `lumina/src/utils/pqc.ts::loadKeypair`
- `lumina/src/hooks/useSession.ts::useSession.openChat` -> `lumina/src/utils/pqc.ts::saveSharedSecret`
- `lumina/src/hooks/useSession.ts::useSession.resetSession` -> `lumina/src/utils/pqc.ts::deleteRatchetState`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket` -> `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/hooks/useSession.ts::useSession.resetSession`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/utils/api.ts::getUserKeys`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/utils/api.ts::getWsToken`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/utils/archive.ts::archiveMessage`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/utils/pqc.ts::decapsulate`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/utils/pqc.ts::hexToBytes`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/utils/pqc.ts::initRatchetAsRecipient`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/utils/pqc.ts::loadKeypair`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/utils/pqc.ts::loadRatchetState`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/utils/pqc.ts::ratchetDecrypt`
- `lumina/src/hooks/useWebSocket.ts::useWebSocket.connect` -> `lumina/src/utils/pqc.ts::saveSharedSecret`
- `lumina/src/utils/api.ts::createSession` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::fetchAPI` -> `lumina/src/utils/api.ts::getCSRFToken`
- `lumina/src/utils/api.ts::getMessages` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::getMySessions` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::getSession` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::getUserKeys` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::getUsers` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::getWsToken` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::loginUser` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::logoutUser` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::registerUser` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::sendMessage` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/api.ts::uploadKeys` -> `lumina/src/utils/api.ts::fetchAPI`
- `lumina/src/utils/archive.ts::archiveMessage` -> `lumina/src/utils/archive.ts::deriveStorageKey`
- `lumina/src/utils/archive.ts::archiveMessage` -> `lumina/src/utils/archive.ts::encryptEntry`
- `lumina/src/utils/archive.ts::archiveMessage` -> `lumina/src/utils/archive.ts::openDB`
- `lumina/src/utils/archive.ts::archiveMessage` -> `lumina/src/utils/archive.ts::toBase64`
- `lumina/src/utils/archive.ts::deleteArchivedSession` -> `lumina/src/utils/archive.ts::openDB`
- `lumina/src/utils/archive.ts::loadArchivedMessages` -> `lumina/src/utils/archive.ts::decryptEntry`
- `lumina/src/utils/archive.ts::loadArchivedMessages` -> `lumina/src/utils/archive.ts::deriveStorageKey`
- `lumina/src/utils/archive.ts::loadArchivedMessages` -> `lumina/src/utils/archive.ts::fromBase64`
- `lumina/src/utils/archive.ts::loadArchivedMessages` -> `lumina/src/utils/archive.ts::openDB`
- `lumina/src/utils/backup.ts::exportBackup` -> `lumina/src/utils/archive.ts::loadArchivedMessages`
- `lumina/src/utils/backup.ts::exportBackup` -> `lumina/src/utils/backup.ts::deriveBackupKey`
- `lumina/src/utils/backup.ts::importBackup` -> `lumina/src/utils/archive.ts::archiveMessage`
- `lumina/src/utils/backup.ts::importBackup` -> `lumina/src/utils/backup.ts::deriveBackupKey`
- `lumina/src/utils/imageFallback.ts` -> `lumina/src/utils/imageFallback.ts::toDataUrl`
- `lumina/src/utils/pqc.ts::aesGcmDecrypt` -> `lumina/src/utils/pqc.ts::importMsgKey`
- `lumina/src/utils/pqc.ts::aesGcmDecrypt` -> `lumina/src/utils/pqc.ts::toBuffer`
- `lumina/src/utils/pqc.ts::aesGcmEncrypt` -> `lumina/src/utils/pqc.ts::importMsgKey`
- `lumina/src/utils/pqc.ts::aesGcmEncrypt` -> `lumina/src/utils/pqc.ts::randomBytes`
- `lumina/src/utils/pqc.ts::aesGcmEncrypt` -> `lumina/src/utils/pqc.ts::toBuffer`
- `lumina/src/utils/pqc.ts::decapsulate` -> `lumina/src/utils/pqc.ts::decapsulate`
- `lumina/src/utils/pqc.ts::decryptMessage` -> `lumina/src/utils/pqc.ts::deriveAESKeyFromSecret`
- `lumina/src/utils/pqc.ts::decryptMessage` -> `lumina/src/utils/pqc.ts::toBuffer`
- `lumina/src/utils/pqc.ts::deriveAESKeyFromSecret` -> `lumina/src/utils/pqc.ts::toBuffer`
- `lumina/src/utils/pqc.ts::encapsulate` -> `lumina/src/utils/pqc.ts::encapsulate`
- `lumina/src/utils/pqc.ts::encryptMessage` -> `lumina/src/utils/pqc.ts::deriveAESKeyFromSecret`
- `lumina/src/utils/pqc.ts::encryptMessage` -> `lumina/src/utils/pqc.ts::randomBytes`
- `lumina/src/utils/pqc.ts::encryptMessage` -> `lumina/src/utils/pqc.ts::toBuffer`
- `lumina/src/utils/pqc.ts::generateIdentityKeypair` -> `lumina/src/utils/pqc.ts::randomBytes`
- `lumina/src/utils/pqc.ts::importMsgKey` -> `lumina/src/utils/pqc.ts::toBuffer`
- `lumina/src/utils/pqc.ts::initRatchetAsRecipient` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/utils/pqc.ts::initRatchetAsRecipient` -> `lumina/src/utils/pqc.ts::saveRatchetState`
- `lumina/src/utils/pqc.ts::initRatchetAsRecipient` -> `lumina/src/utils/pqc.ts::saveSharedSecret`
- `lumina/src/utils/pqc.ts::initRatchetAsSender` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/utils/pqc.ts::initRatchetAsSender` -> `lumina/src/utils/pqc.ts::randomBytes`
- `lumina/src/utils/pqc.ts::initRatchetAsSender` -> `lumina/src/utils/pqc.ts::saveRatchetState`
- `lumina/src/utils/pqc.ts::initRatchetAsSender` -> `lumina/src/utils/pqc.ts::saveSharedSecret`
- `lumina/src/utils/pqc.ts::kdfChainKey` -> `flood/pqc/pqc_primitives.py::Dilithium.sign`
- `lumina/src/utils/pqc.ts::kdfChainKey` -> `lumina/src/utils/pqc.ts::toBuffer`
- `lumina/src/utils/pqc.ts::kdfRootKey` -> `lumina/src/utils/pqc.ts::toBuffer`
- `lumina/src/utils/pqc.ts::loadKeypair` -> `lumina/src/utils/pqc.ts::hexToBytes`
- `lumina/src/utils/pqc.ts::loadSharedSecret` -> `lumina/src/utils/pqc.ts::hexToBytes`
- `lumina/src/utils/pqc.ts::ratchetDecrypt` -> `lumina/src/utils/pqc.ts::aesGcmDecrypt`
- `lumina/src/utils/pqc.ts::ratchetDecrypt` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/utils/pqc.ts::ratchetDecrypt` -> `lumina/src/utils/pqc.ts::decapsulate`
- `lumina/src/utils/pqc.ts::ratchetDecrypt` -> `lumina/src/utils/pqc.ts::hexToBytes`
- `lumina/src/utils/pqc.ts::ratchetDecrypt` -> `lumina/src/utils/pqc.ts::kdfChainKey`
- `lumina/src/utils/pqc.ts::ratchetDecrypt` -> `lumina/src/utils/pqc.ts::kdfRootKey`
- `lumina/src/utils/pqc.ts::ratchetDecrypt` -> `lumina/src/utils/pqc.ts::loadRatchetState`
- `lumina/src/utils/pqc.ts::ratchetDecrypt` -> `lumina/src/utils/pqc.ts::saveRatchetState`
- `lumina/src/utils/pqc.ts::ratchetEncrypt` -> `lumina/src/utils/pqc.ts::aesGcmEncrypt`
- `lumina/src/utils/pqc.ts::ratchetEncrypt` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/utils/pqc.ts::ratchetEncrypt` -> `lumina/src/utils/pqc.ts::encapsulate`
- `lumina/src/utils/pqc.ts::ratchetEncrypt` -> `lumina/src/utils/pqc.ts::hexToBytes`
- `lumina/src/utils/pqc.ts::ratchetEncrypt` -> `lumina/src/utils/pqc.ts::kdfChainKey`
- `lumina/src/utils/pqc.ts::ratchetEncrypt` -> `lumina/src/utils/pqc.ts::kdfRootKey`
- `lumina/src/utils/pqc.ts::ratchetEncrypt` -> `lumina/src/utils/pqc.ts::loadRatchetState`
- `lumina/src/utils/pqc.ts::ratchetEncrypt` -> `lumina/src/utils/pqc.ts::randomBytes`
- `lumina/src/utils/pqc.ts::ratchetEncrypt` -> `lumina/src/utils/pqc.ts::saveRatchetState`
- `lumina/src/utils/pqc.ts::saveKeypair` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/utils/pqc.ts::saveSharedSecret` -> `lumina/src/utils/pqc.ts::bytesToHex`
- `lumina/src/utils/pqc.ts::signMessage` -> `flood/pqc/pqc_primitives.py::Dilithium.sign`
- `lumina/src/utils/pqc.ts::verifyMessage` -> `flood/pqc/pqc_primitives.py::Dilithium.verify`

## File imports

- `flood/backfillkey.py` -> `flood/qcw/models.py`
- `flood/pqc/protocol.py` -> `flood/pqc/pqc_primitives.py`
- `flood/qcw/admin.py` -> `flood/qcw/models.py`
- `flood/qcw/consumers.py` -> `flood/qcw/models.py`
- `flood/qcw/routing.py` -> `flood/qcw/consumers.py`
- `flood/qcw/urls.py` -> `flood/qcw/__init__.py`
- `flood/qcw/views.py` -> `flood/qcw/models.py`
- `lumina/src/App.tsx` -> `lumina/src/components/BackupModal.tsx`
- `lumina/src/App.tsx` -> `lumina/src/components/ChatWindow.tsx`
- `lumina/src/App.tsx` -> `lumina/src/components/ContactsPage.tsx`
- `lumina/src/App.tsx` -> `lumina/src/components/LoginPage.tsx`
- `lumina/src/App.tsx` -> `lumina/src/components/Sidebar.tsx`
- `lumina/src/App.tsx` -> `lumina/src/components/SignupPage.tsx`
- `lumina/src/App.tsx` -> `lumina/src/hooks/useChatActions.ts`
- `lumina/src/App.tsx` -> `lumina/src/hooks/useSession.ts`
- `lumina/src/App.tsx` -> `lumina/src/hooks/useWebSocket.ts`
- `lumina/src/App.tsx` -> `lumina/src/types.ts`
- `lumina/src/App.tsx` -> `lumina/src/utils/api.ts`
- `lumina/src/App.tsx` -> `lumina/src/utils/archive.ts`
- `lumina/src/components/BackupModal.tsx` -> `lumina/src/utils/backup.ts`
- `lumina/src/components/BackupModal.tsx` -> `lumina/src/utils/pqc.ts`
- `lumina/src/components/ChatWindow.tsx` -> `lumina/src/types.ts`
- `lumina/src/components/ContactsPage.tsx` -> `lumina/src/utils/api.ts`
- `lumina/src/components/LoginPage.tsx` -> `lumina/src/types.ts`
- `lumina/src/components/LoginPage.tsx` -> `lumina/src/utils/api.ts`
- `lumina/src/components/LoginPage.tsx` -> `lumina/src/utils/pqc.ts`
- `lumina/src/components/Sidebar.tsx` -> `lumina/src/types.ts`
- `lumina/src/components/SignupPage.tsx` -> `lumina/src/types.ts`
- `lumina/src/components/SignupPage.tsx` -> `lumina/src/utils/api.ts`
- `lumina/src/components/SignupPage.tsx` -> `lumina/src/utils/pqc.ts`
- `lumina/src/constants.ts` -> `lumina/src/types.ts`
- `lumina/src/hooks/useChatActions.ts` -> `lumina/src/types.ts`
- `lumina/src/hooks/useChatActions.ts` -> `lumina/src/utils/api.ts`
- `lumina/src/hooks/useChatActions.ts` -> `lumina/src/utils/archive.ts`
- `lumina/src/hooks/useChatActions.ts` -> `lumina/src/utils/pqc.ts`
- `lumina/src/hooks/useSession.ts` -> `lumina/src/types.ts`
- `lumina/src/hooks/useSession.ts` -> `lumina/src/utils/api.ts`
- `lumina/src/hooks/useSession.ts` -> `lumina/src/utils/pqc.ts`
- `lumina/src/hooks/useWebSocket.ts` -> `lumina/src/types.ts`
- `lumina/src/hooks/useWebSocket.ts` -> `lumina/src/utils/api.ts`
- `lumina/src/hooks/useWebSocket.ts` -> `lumina/src/utils/archive.ts`
- `lumina/src/hooks/useWebSocket.ts` -> `lumina/src/utils/pqc.ts`
- `lumina/src/main.tsx` -> `lumina/src/App.tsx`
- `lumina/src/utils/backup.ts` -> `lumina/src/utils/archive.ts`

## Task

Based only on the graph above (a map of files, functions, calls and imports extracted offline from the source — call resolution is name-based, so a few edges may be missing or ambiguous):

1. Explain what this codebase does and how its parts fit together.
2. Trace the main execution flow(s) through the call graph.
3. Flag likely problem spots: highly-coupled files, orphaned functions, and import/call cycles.
