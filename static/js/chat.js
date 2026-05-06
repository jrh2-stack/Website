(function () {
  const script = document.currentScript;
  const peerId = script.dataset.peerId;
  const username = script.dataset.username;

  const messagesEl = document.getElementById("chat-messages");
  const form = document.getElementById("chat-form");
  const input = document.getElementById("chat-input");

  const proto = location.protocol === "https:" ? "wss" : "ws";
  const ws = new WebSocket(`${proto}://${location.host}/chats/${peerId}/ws`);

  ws.addEventListener("message", (event) => {
    try {
      const msg = JSON.parse(event.data);
      appendMessage(msg.sender_username, msg.body, msg.sender_username === username);
    } catch (_) {}
  });

  form.addEventListener("submit", (e) => {
    e.preventDefault();
    const text = input.value.trim();
    if (!text || ws.readyState !== WebSocket.OPEN) return;
    ws.send(text);
    input.value = "";
  });

  function appendMessage(sender, body, mine) {
    const div = document.createElement("div");
    div.className = "message " + (mine ? "mine" : "theirs");
    div.innerHTML =
      `<span class="msg-author">${escHtml(sender)}</span>` +
      `<div class="msg-body">${escHtml(body)}</div>`;
    messagesEl.appendChild(div);
    messagesEl.scrollTop = messagesEl.scrollHeight;
  }

  function escHtml(s) {
    return s.replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;");
  }

  // Scroll to bottom on load
  messagesEl.scrollTop = messagesEl.scrollHeight;
})();
