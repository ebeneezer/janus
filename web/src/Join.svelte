<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
<script lang="ts">
 import QrInput from './QrInput.svelte'
 import {consent} from './joinConsent.svelte'
</script>
<main class="join">
 <section>
  <h2><img src="/assets/janus-app-icon-256.png" alt="" width="36" height="36">Join a Hive</h2>
  <div class="pad stack">
   <QrInput/>
   {#if consent.code}
    <p>Confirm this browser once on <strong><bdi>{location.hostname}</bdi></strong>. Run this command on the client as its service user. Janus continues automatically.</p>
    <code>janusd --approve-join {consent.code} {location.port||80}</code>
    {#if consent.waiting}<p role="status">Waiting for confirmation. Your QR image stays in this browser.</p>{/if}
    <small>Use HTTP only on a trusted network.</small>
   {/if}
  </div>
 </section>
</main>
<style>
 code{display:block;padding:10px;user-select:all;overflow-wrap:anywhere;border:1px solid currentColor;border-radius:6px}
</style>
