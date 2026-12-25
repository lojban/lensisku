// MathJax 3 needs sequential typesetting. Start the queue with the script load
// so a preview arriving early waits once instead of polling an empty API.
let pending = Promise.resolve()

export function loadMathJax() {
  const script = document.createElement('script')
  script.src = 'https://cdn.jsdelivr.net/npm/mathjax@3/es5/tex-mml-chtml.js'
  script.async = true
  pending = new Promise<void>((resolve) => {
    script.onload = () => resolve()
    script.onerror = () => resolve()
  })
  document.head.appendChild(script)
}

export function typesetMath(element: HTMLElement) {
  pending = pending
    .then(async () => {
      if (element.isConnected) await window.MathJax?.typesetPromise?.([element])
    })
    .catch(() => {
      // One invalid formula must not prevent later previews from rendering.
    })
  return pending
}
