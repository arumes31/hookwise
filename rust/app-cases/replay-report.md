# App replay

Build: `rust/app/target/debug/run-original`

Passed: 474/480

Fallback rate: 0.2% (1/480 cases answered by the original)

## Distinct differences

| Cases | Id | Where | Kind |
| ---: | --- | --- | --- |
| 5 | `6b521040` | `body` | text |
| 1 | `1fee5463` | `header allow` | text |

## Failing cases

### 050-logout-get-not-allowed

Arguments: `GET /logout`

at header allow, line 1, column 1, char 0: expected "⟨P⟩OST, OPTIONS", got "⟨O⟩PTIONS, POST"

header allow:

```diff
- POST, OPTIONS
+ OPTIONS, POST
```

### 300-history-admin

Arguments: `GET /history`

at body, line 704, column 39, char 52159: expected "…ser-select-all\">⟨⟩", got "…ser-select-all\">⟨7⟩60c873a-94c1-47.…"

body:

```diff
  ⋮
      </td>
  
      <td class="py-3 text-secondary font-monospace small" data-request-id="[..]">
-         <span class="user-select-all">[..]-44...</span>
+         <span class="user-select-all">760c873a-94c1-47...</span>
          <button class="btn btn-sm btn-link p-0 ms-1 opacity-50" data-hw-arg="[..]" onclick="copyToClipboard(this.dataset.hwArg)"
              data-tooltip="Copy Full ID" aria-label="Copy full request ID">
              <svg class="hw-icon" width="10" height="10" aria-hidden="true" focusable="false"><use href="#i-clipboard"></use></svg>
  ⋮
```

### 301-history-viewer

Arguments: `GET /history`

at body, line 677, column 39, char 50615: expected "…ser-select-all\">⟨⟩", got "…ser-select-all\">⟨7⟩60c873a-94c1-47.…"

body:

```diff
  ⋮
      </td>
  
      <td class="py-3 text-secondary font-monospace small" data-request-id="[..]">
-         <span class="user-select-all">[..]-44...</span>
+         <span class="user-select-all">760c873a-94c1-47...</span>
          <button class="btn btn-sm btn-link p-0 ms-1 opacity-50" data-hw-arg="[..]" onclick="copyToClipboard(this.dataset.hwArg)"
              data-tooltip="Copy Full ID" aria-label="Copy full request ID">
              <svg class="hw-icon" width="10" height="10" aria-hidden="true" focusable="false"><use href="#i-clipboard"></use></svg>
  ⋮
```

### 306-history-hx-partial

Arguments: `GET '/history?partial=true'`

at body, line 41, column 39, char 1401: expected "…ser-select-all\">⟨⟩", got "…ser-select-all\">⟨7⟩60c873a-94c1-47.…"

body:

```diff
  ⋮
      </td>
  
      <td class="py-3 text-secondary font-monospace small" data-request-id="[..]">
-         <span class="user-select-all">[..]-44...</span>
+         <span class="user-select-all">760c873a-94c1-47...</span>
          <button class="btn btn-sm btn-link p-0 ms-1 opacity-50" data-hw-arg="[..]" onclick="copyToClipboard(this.dataset.hwArg)"
              data-tooltip="Copy Full ID" aria-label="Copy full request ID">
              <svg class="hw-icon" width="10" height="10" aria-hidden="true" focusable="false"><use href="#i-clipboard"></use></svg>
  ⋮
```

### 314-history-page-junk

Arguments: `GET '/history?page=abc'`

at body, line 704, column 39, char 52159: expected "…ser-select-all\">⟨⟩", got "…ser-select-all\">⟨7⟩60c873a-94c1-47.…"

body:

```diff
  ⋮
      </td>
  
      <td class="py-3 text-secondary font-monospace small" data-request-id="[..]">
-         <span class="user-select-all">[..]-44...</span>
+         <span class="user-select-all">760c873a-94c1-47...</span>
          <button class="btn btn-sm btn-link p-0 ms-1 opacity-50" data-hw-arg="[..]" onclick="copyToClipboard(this.dataset.hwArg)"
              data-tooltip="Copy Full ID" aria-label="Copy full request ID">
              <svg class="hw-icon" width="10" height="10" aria-hidden="true" focusable="false"><use href="#i-clipboard"></use></svg>
  ⋮
```

### 389-history-after-deletes

Arguments: `GET '/history?partial=true'`

at body, line 605, column 39, char 27249: expected "…ser-select-all\">⟨⟩", got "…ser-select-all\">⟨7⟩60c873a-94c1-47.…"

body:

```diff
  ⋮
      </td>
  
      <td class="py-3 text-secondary font-monospace small" data-request-id="[..]">
-         <span class="user-select-all">[..]-44...</span>
+         <span class="user-select-all">760c873a-94c1-47...</span>
          <button class="btn btn-sm btn-link p-0 ms-1 opacity-50" data-hw-arg="[..]" onclick="copyToClipboard(this.dataset.hwArg)"
              data-tooltip="Copy Full ID" aria-label="Copy full request ID">
              <svg class="hw-icon" width="10" height="10" aria-hidden="true" focusable="false"><use href="#i-clipboard"></use></svg>
  ⋮
```
