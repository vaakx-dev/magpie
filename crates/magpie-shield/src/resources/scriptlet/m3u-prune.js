function m3uPrune(pattern, urlPattern) {
  const PLAYLIST_HEADER = "#EXTM3U";
  const matches = matcher(pattern);
  const spansLines = /\\n|\n/.test(pattern);
  const pruneText = textReplacer(pattern, "");
  const pruneLines = (text) =>
    text
      .split("\n")
      .filter((line, index, lines) => {
        const segmentOf = (next) => next !== undefined && !next.startsWith("#") && matches(next);
        if (line.startsWith("#EXTINF")) return !segmentOf(lines[index + 1]);
        return !matches(line);
      })
      .join("\n");
  const prune = (text) => {
    if (!text.trimStart().startsWith(PLAYLIST_HEADER)) return text;
    return spansLines ? pruneText(text) : pruneLines(text);
  };
  editResponses(requestMatcher(urlPattern), prune);
}
