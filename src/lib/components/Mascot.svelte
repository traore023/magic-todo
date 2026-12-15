<script lang="ts">
  // Magic To-Do's mascot: a calm little frog. Eyes closed while resting, open and
  // happy when the break is over or a day is completed.
  let { mood = "rest", size = 160 }: { mood?: "rest" | "happy"; size?: number } = $props();
</script>

<svg class="frog" class:happy={mood === "happy"} width={size} height={size * 0.9} viewBox="0 0 200 180" aria-hidden="true">
  <defs>
    <radialGradient id="frog-skin" cx="40%" cy="30%" r="80%">
      <stop offset="0" stop-color="#8ee49a" />
      <stop offset="1" stop-color="#3fae5c" />
    </radialGradient>
  </defs>

  <!-- feet -->
  <ellipse cx="58" cy="166" rx="22" ry="9" fill="#3a9e54" />
  <ellipse cx="142" cy="166" rx="22" ry="9" fill="#3a9e54" />

  <!-- body and eye bumps -->
  <circle cx="64" cy="60" r="30" fill="url(#frog-skin)" />
  <circle cx="136" cy="60" r="30" fill="url(#frog-skin)" />
  <ellipse cx="100" cy="115" rx="78" ry="58" fill="url(#frog-skin)" />
  <ellipse cx="100" cy="135" rx="46" ry="32" fill="#d9f5c8" />

  <!-- eyes -->
  {#if mood === "happy"}
    <circle cx="64" cy="58" r="19" fill="#fff" />
    <circle cx="136" cy="58" r="19" fill="#fff" />
    <circle class="pupil" cx="67" cy="60" r="9" fill="#1c2a22" />
    <circle class="pupil" cx="133" cy="60" r="9" fill="#1c2a22" />
    <circle cx="70" cy="56" r="3" fill="#fff" />
    <circle cx="136" cy="56" r="3" fill="#fff" />
  {:else}
    <path d="M50 62 Q64 72 78 62" fill="none" stroke="#1c2a22" stroke-width="4.5" stroke-linecap="round" />
    <path d="M122 62 Q136 72 150 62" fill="none" stroke="#1c2a22" stroke-width="4.5" stroke-linecap="round" />
  {/if}

  <!-- cheeks and smile -->
  <ellipse cx="52" cy="104" rx="11" ry="6" fill="#ff8fa3" opacity="0.55" />
  <ellipse cx="148" cy="104" rx="11" ry="6" fill="#ff8fa3" opacity="0.55" />
  {#if mood === "happy"}
    <path d="M78 100 Q100 124 122 100 Q100 110 78 100Z" fill="#1c2a22" />
  {:else}
    <path d="M84 102 Q100 114 116 102" fill="none" stroke="#1c2a22" stroke-width="4" stroke-linecap="round" />
  {/if}

  <!-- little hands on the belly -->
  <ellipse cx="74" cy="140" rx="12" ry="8" fill="#4fbf68" transform="rotate(-20 74 140)" />
  <ellipse cx="126" cy="140" rx="12" ry="8" fill="#4fbf68" transform="rotate(20 126 140)" />

  {#if mood === "rest"}
    <g class="zzz" fill="#c9c3ff" font-family="var(--font)" font-weight="700">
      <text x="160" y="34" font-size="16">z</text>
      <text x="172" y="20" font-size="12">z</text>
    </g>
  {/if}
</svg>

<style>
  .frog {
    overflow: visible;
    transform-origin: 50% 100%;
    animation: breathe 8s ease-in-out infinite;
  }
  .happy {
    animation: hop 1.1s var(--ease-spring, ease) 2;
  }
  .zzz {
    animation: float 3s ease-in-out infinite;
  }
  @keyframes breathe {
    0%,
    100% {
      transform: scale(0.94, 0.92);
    }
    50% {
      transform: scale(1.02, 1.04);
    }
  }
  @keyframes hop {
    0%,
    100% {
      transform: translateY(0);
    }
    40% {
      transform: translateY(-18px) scale(1.03);
    }
  }
  @keyframes float {
    0%,
    100% {
      opacity: 0.3;
      transform: translateY(4px);
    }
    50% {
      opacity: 1;
      transform: translateY(-4px);
    }
  }
</style>
