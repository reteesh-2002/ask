// Current personal assistant queue. Previous board preserved in docs/preview-board.js.
window.askBoard = {
  updated:"19 Dec 2026", revision:"Assistant scope 1", current:1,
  headline:"Get things done on this laptop",
  note:"One workflow at a time. Verify the result on local evidence. The old preview roadmap is paused.",
  demo:"Super + A → Find my resumes in Documents → Open the Python one → Confirm the exact file",
  milestones:["Find and open","Understand this laptop","Act safely"],
  groups:[
    [
      ["058","Find my resumes in Documents","Ready","Codex","From Super + A, search the requested folder offline. Show numbered files and paths. Explain search limits and empty results.","Start with synthetic files. Test spaces, missing folders and no matches."],
      ["059","Open the Python one","Planned","Codex","Use only the previous result set. Clarify ambiguity, recheck the target, confirm the exact path and report the launch outcome. Clear must forget results."]
    ],[
      ["060","What is using my RAM?","Planned","Codex","Show measured memory and process groups offline. Explain shared memory and unavailable readings."],
      ["061","Why is my laptop slow?","Planned","Codex","Compare CPU, memory and disk samples. Identify evidence or state uncertainty without guessing a cause."],
      ["062","Is this app installed?","Planned","Codex","Check local package and launcher sources. Resolve a typo by asking. Distinguish unknown from absent."],
      ["063","What changed in this project?","Planned","Codex","Read Git status from an explicitly chosen repository. Report changed paths without altering files or reading secrets."]
    ],[
      ["064","Open an installed app","Planned","Codex","Resolve the local launcher, confirm the chosen app and report launch failure honestly."],
      ["065","Create a folder in Downloads","Planned","Codex","Preview a scoped destination, confirm it and verify creation. Refuse traversal, conflicts and stale approvals."],
      ["066","Organize selected downloads","Planned","Codex","Preview exact moves. On approval verify destinations, avoid overwrites and offer safe undo."],
      ["067","Remember my certificates folder","Planned","Codex","Save only an explicitly approved path. Recall it later, support deletion and respect private mode."]
    ]
  ],
  activity:[
    ["Selection tools","Writing tools remain available by request. Plain text now opens without the toolbar."],
    ["Scope locked","The ten rows are proposed acceptance tests. Existing features need evidence before being marked verified."],
    ["Previous preview","See docs/preview-board.js for the prior queue. Translation, packaging and unrelated benchmarks are paused."]
  ]
};
