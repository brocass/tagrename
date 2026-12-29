<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512">
  <title>Tag:Rename</title>
  <desc>A music tag: a label in the main color pierced by a hole and carrying a pale pair of notes, with a text cursor in the accent, each piece with a hard shadow.</desc>
  <defs>
    <linearGradient id="tag" x1="0" y1="0" x2="1" y2="1">
      <stop stop-color="{{ icon_main }}"/>
      <stop offset="1" stop-color="{{ icon_main_end }}"/>
    </linearGradient>
  </defs>
  <g transform="translate(256 256) scale(1.2) translate(-256 -256)">
    <!-- The tag; one hard shadow, as Hype's slides. -->
    <path d="M104 102H326Q352 102 370 120L454 232Q466 248 454 264L370 376Q352 394 326 394H104Q68 394 68 358V138Q68 102 104 102Z" fill="{{ icon_shadow }}" transform="translate(0 8)"/>
    <path d="M104 102H326Q352 102 370 120L454 232Q466 248 454 264L370 376Q352 394 326 394H104Q68 394 68 358V138Q68 102 104 102Z" fill="url(#tag)"/>
    <!-- The punched hole. -->
    <circle cx="128" cy="248" r="26" fill="{{ icon_shadow }}"/>
    <circle cx="128" cy="244" r="26" fill="{{ icon_body }}"/>
    <!-- A pair of notes in paper, raised with a hard shadow. -->
    <g fill="{{ icon_shadow }}" transform="translate(0 7)">
      <rect x="228" y="182" width="18" height="136" rx="9"/>
      <rect x="356" y="154" width="18" height="136" rx="9"/>
      <path d="M228 174L374 142V170L228 202Z"/>
      <ellipse cx="214" cy="316" rx="30" ry="22" transform="rotate(-18 214 316)"/>
      <ellipse cx="342" cy="288" rx="30" ry="22" transform="rotate(-18 342 288)"/>
    </g>
    <g fill="{{ icon_paper }}">
      <rect x="228" y="182" width="18" height="136" rx="9"/>
      <rect x="356" y="154" width="18" height="136" rx="9"/>
      <path d="M228 174L374 142V170L228 202Z"/>
      <ellipse cx="214" cy="316" rx="30" ry="22" transform="rotate(-18 214 316)"/>
      <ellipse cx="342" cy="288" rx="30" ry="22" transform="rotate(-18 342 288)"/>
    </g>
  </g>
</svg>
