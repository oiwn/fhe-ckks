// Fade-in on scroll and the hero's "ciphertext" hex stream.
// Both are decoration: without JS every section is visible.
(function () {
  var still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  var items = document.querySelectorAll(".reveal");
  if (still || !("IntersectionObserver" in window)) {
    items.forEach(function (el) { el.classList.add("is-visible"); });
  } else {
    var observer = new IntersectionObserver(function (entries) {
      entries.forEach(function (entry) {
        if (entry.isIntersecting) {
          entry.target.classList.add("is-visible");
          observer.unobserve(entry.target);
        }
      });
    }, { rootMargin: "0px 0px -10% 0px" });
    items.forEach(function (el) { observer.observe(el); });
  }

  // Random residues, like the coefficients of a ciphertext mod q.
  var stream = document.querySelector("[data-hex-stream]");
  if (stream) {
    var words = [];
    for (var i = 0; i < 600; i++) {
      words.push(Math.floor(Math.random() * 0xffffffff).toString(16).padStart(8, "0"));
    }
    var text = words.join(" ");
    stream.textContent = text + " " + text; // two copies: the CSS scroll loops
  }
})();
