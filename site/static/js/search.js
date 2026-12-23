// Site search: Zola writes search_index.en.json (url, title, description,
// body per page);
// this script loads it on first focus and lists pages whose title,
// description or text contain every typed word. No library, no server.
(function () {
  var input = document.getElementById("search-input");
  var list = document.getElementById("search-results");
  if (!input || !list) return;

  var index = null;
  var MAX = 8;

  function load() {
    if (index) return Promise.resolve(index);
    return fetch(input.dataset.index)
      .then(function (res) { return res.json(); })
      .then(function (data) {
        index = data.map(function (doc) {
          var text = [doc.title, doc.description, doc.body].join(" ");
          var url = doc.url || doc.path;
          return { title: doc.title || url, path: url, body: doc.body || "", text: text.toLowerCase() };
        });
        return index;
      });
  }

  // A short excerpt around the first match.
  function snippet(body, word) {
    var at = body.toLowerCase().indexOf(word);
    if (at < 0) return body.slice(0, 90);
    var start = Math.max(0, at - 40);
    return (start > 0 ? "..." : "") + body.slice(start, start + 110) + "...";
  }

  function render(query) {
    var words = query.toLowerCase().split(/\s+/).filter(Boolean);
    list.replaceChildren();
    if (!words.length) { list.hidden = true; return; }
    var hits = index.filter(function (doc) {
      return words.every(function (w) { return doc.text.indexOf(w) >= 0; });
    });
    hits.sort(function (a, b) {
      return (b.title.toLowerCase().indexOf(words[0]) >= 0) - (a.title.toLowerCase().indexOf(words[0]) >= 0);
    });
    if (!hits.length) {
      var none = document.createElement("li");
      none.className = "search__empty";
      none.textContent = "No pages match";
      list.append(none);
    }
    hits.slice(0, MAX).forEach(function (doc) {
      var li = document.createElement("li");
      var a = document.createElement("a");
      a.href = doc.path;
      var title = document.createElement("strong");
      title.textContent = doc.title;
      var text = document.createElement("span");
      text.textContent = snippet(doc.body, words[0]);
      a.append(title, text);
      li.append(a);
      list.append(li);
    });
    list.hidden = false;
  }

  input.addEventListener("focus", function () { load().catch(function () {}); });
  input.addEventListener("input", function () {
    load().then(function () { render(input.value); }).catch(function () {
      list.hidden = true;
    });
  });
  input.addEventListener("keydown", function (e) {
    if (e.key === "Escape") { input.value = ""; list.hidden = true; input.blur(); }
    if (e.key === "Enter") {
      var first = list.querySelector("a");
      if (first) window.location.href = first.href;
    }
  });
  document.addEventListener("click", function (e) {
    if (!e.target.closest(".search")) list.hidden = true;
  });
})();
