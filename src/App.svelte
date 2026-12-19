<script lang="ts">
  let count = $state(0);
  let connected = $state(false);

  const ws = new WebSocket("ws://127.0.0.1:3000/ws");
  ws.onopen = () => (connected = true);
  ws.onclose = () => (connected = false);
  ws.onmessage = (event) => (count = Number(event.data));

  function cast() {
    ws.send("click");
  }
</script>

<main>
  <h1>🐟 {count}</h1>
  <button onclick={cast} disabled={!connected}>Cast line</button>
  <p>{connected ? "Connected to server" : "Connecting..."}</p>
</main>
