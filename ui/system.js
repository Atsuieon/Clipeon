// macOS: kilka napisów i opcji inaczej niż na Windows (pasek menu zamiast paska zadań, jeden sposób
// przechwytywania). Działa przed jezyk.js, więc nowe napisy też się tłumaczą.
(() => {
  if (!/Macintosh|Mac OS X/.test(navigator.userAgent)) return;
  document.documentElement.classList.add("mac");
  const autostart = document.querySelector('label[for="autostart"]');
  if (autostart) {
    autostart.textContent = "Uruchamiaj razem z macOS";
    const pomoc = autostart.parentElement.querySelector(".pomoc");
    if (pomoc) pomoc.textContent = "Clipeon działa w tle jako ikona na pasku menu u góry ekranu.";
  }
  // Na Macu obraz zawsze daje ScreenCaptureKit — wybór sposobu przechwytywania nic by nie zmienił
  document.getElementById("metoda")?.closest(".ust")?.setAttribute("hidden", "");
})();
