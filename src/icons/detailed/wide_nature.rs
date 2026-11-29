pub(super) const AURORA: &str = r##"
<defs>
  <clipPath id="aurora-frame"><path d="M0 0h24v13.5H0z"/></clipPath>
  <linearGradient id="aurora-sky" x2=".29" y2="1"><stop stop-color="#14182F"/><stop offset=".56" stop-color="#213B55"/><stop offset="1" stop-color="#4E999B"/></linearGradient>
  <linearGradient id="aurora-silk" x1=".25" y1=".04" x2=".43" y2=".98"><stop stop-color="#C2A6F8" stop-opacity=".08"/><stop offset=".39" stop-color="#92D4ED" stop-opacity=".43"/><stop offset=".79" stop-color="currentColor"/><stop offset="1" stop-color="#ABFFD0"/></linearGradient>
  <path id="aurora-pine" d="m0 0-.17.65h.08l-.23.58h.14l-.32.63h.37v.23h.22v-.23h.37l-.33-.63h.14l-.24-.58h.07Z"/>
</defs>
<g clip-path="url(#aurora-frame)" stroke="none">
  <path fill="url(#aurora-sky)" d="M0 0h24v13.5H0z"/>
  <g fill="#E8FCF5"><circle cx="2.6" cy="2.3" r=".055"/><circle cx="4.9" cy="1.15" r=".07"/><circle cx="7.2" cy="3.05" r=".04"/><circle cx="12.85" cy="1.2" r=".06"/><circle cx="17.45" cy="2.78" r=".045"/><circle cx="21.54" cy="1.25" r=".07"/><path d="m10.5 2.38.07.23.23.07-.23.07-.07.22-.07-.22-.23-.07.23-.07Z"/></g>
  <g class="part" style="--phase:.22">
    <path d="M-4 3.8C.2 4.9 3.2 1.5 6.5 2.5s4.9 4.3 9.5 3.2 6.2-5.1 11.7-5.1v2C22.8 2.2 20.4 7.2 16 7.8 10.4 8.6 8.6 3.1 5.8 3.2 3.3 2.9.6 6.1-4 5.4Z" fill="#A999E2" opacity=".48"/>
    <path d="M-3.5 5.35C.8 6 3.06 2.53 5.92 3.25S11 8.07 15.56 7.52 21.31 3.14 26.8 2.69" fill="none" stroke="#C2AEF0" stroke-width=".09"/>
  </g>
  <g class="part">
    <path d="M-4 5.5C.3 2 4.3 7.38 8.7 5.92S13.35.26 18.1 1.35c2.92.68 5.45.52 9.3-1.57v3.35c-3.76 2.22-7.15.28-9.66.72-4.29.74-5.39 5.23-9.37 5.09C3.76 8.8.7 4.94-4 8.43Z" fill="url(#aurora-silk)"/>
    <path d="M-4 8.42C.81 4.95 4.08 8.97 8.38 8.89c4.38-.07 5.56-4.65 9.37-5.05 3.06-.33 5.99 1.37 9.65-.72" fill="none" stroke="#B5FFDA" stroke-width=".13"/>
    <path d="m2.25 4.98-.1 1.43m.92-.9-.1 1.21m5.21.1-.24 1.38m1.06-1.86-.27 1.78m6.2-6.22-.25 2.18m.98-2.68-.2 1.55m5.15-.98-.06 1.31" fill="none" stroke="#C3FEE8" stroke-width=".075" opacity=".54"/>
  </g>
  <path d="m0 10.48 2.3-.98 1.3.47 2.8-2.05 2.7 1.92 2.32-1.28 2.05.96 1.9-.73 2.48.99 3.04-2.27L24 9.43v2.23H0Z" fill="#385773"/>
  <path d="m4.51 9.29 1.89-1.37 1.86 1.33-1.46-.47-.31.18-.54-.32Zm14.85-.41 1.53-1.37 1.63 1.08-1.43-.4-.61.44Z" fill="#A9DADF"/>
  <path d="M0 10.13 3 10.7 8.3 10.28 12 10.71 17.15 10.17 21.4 10.56 24 10.15v3.35H0Z" fill="#244857"/>
  <path d="M4.03 11.3q6.2-.74 9.1-.31l-1.7.23Zm3.03.52 10.41-.35-5.71.62Zm4.8.75 4.67-.41 2.28.08Z" fill="#82D8C1" opacity=".6"/>
  <path d="m0 10 2.04.31 3.06.76-2.21.12L0 11.1Zm24 1.54-3.43.07-3.77 1.13 1.43.19-3.91.57H24Z" fill="#112C3A"/>
  <g fill="#112C3A"><use href="#aurora-pine" transform="translate(.48 8.28)"/><use href="#aurora-pine" transform="translate(1.11 8.78) scale(.8)"/><use href="#aurora-pine" transform="translate(1.75 9.1) scale(.72)"/><use href="#aurora-pine" transform="translate(22.2 9.46) scale(1.1)"/><use href="#aurora-pine" transform="translate(23.15 8.7) scale(1.45)"/></g>
</g>"##;

pub(super) const TIDES: &str = r##"
<defs>
  <clipPath id="tidal-frame"><path d="M0 0h24v13.5H0z"/></clipPath>
  <clipPath id="tidal-disc"><circle cx="7.55" cy="5.02" r="2.95"/></clipPath>
  <linearGradient id="tidal-sky" x1="0" x2="0" y2="1"><stop stop-color="#F9D9AE"/><stop offset="1" stop-color="#FFF0CF"/></linearGradient>
  <path id="tidal-line" d="M-12 0c2.95 0 3.05-2.28 6-2.28S-2.95 0 0 0s3.05-2.28 6-2.28S9.05 0 12 0s3.05-2.28 6-2.28S21.05 0 24 0s3.05-2.28 6-2.28S33.05 0 36 0s3.05-2.28 6-2.28S45.05 0 48 0"/>
  <path id="tidal-fill" d="M-12 0c2.95 0 3.05-2.28 6-2.28S-2.95 0 0 0s3.05-2.28 6-2.28S9.05 0 12 0s3.05-2.28 6-2.28S21.05 0 24 0s3.05-2.28 6-2.28S33.05 0 36 0s3.05-2.28 6-2.28S45.05 0 48 0v13h-60Z"/>
</defs>
<g clip-path="url(#tidal-frame)" stroke="none">
  <rect width="24" height="13.5" fill="url(#tidal-sky)"/>
  <circle cx="7.55" cy="5.02" r="2.95" fill="#EC8255"/>
  <path clip-path="url(#tidal-disc)" d="m4 6.2 7.5-.11M4 6.7l7.4-.14M4 7.18l7.4-.08" fill="none" stroke="#FFDBA6" stroke-width=".13"/>
  <path d="m0 7.45 3.5-.2 2.14.22 4.36-.32 2.85.13 3.22-.35 2.3-.04 2.77-1.06L24 5.42v3.78H0Z" fill="#8A9D9B"/>
  <path d="m17.22 6.96 3.41-.61 1.55-.81L24 5.42v1.44l-1.9-.16-1.71.31Z" fill="#667E82"/>
  <path d="M15.67 2.53q.39-.1.64.25.08-.43.48-.59m.47 1.06q.31-.07.47.2.06-.29.31-.39" stroke="#725966" stroke-width=".088" fill="none"/>
  <g transform="translate(0 8.72) scale(1 .53)"><g class="part"><use href="#tidal-fill" fill="#89C8B7"/><use href="#tidal-line" fill="none" stroke="#F8E7BB" stroke-width=".21"/></g></g>
  <g transform="translate(4.8 10.72) scale(1.23 .88)"><g class="part" style="--phase:.19">
    <use href="#tidal-fill" fill="currentColor"/><g fill="none"><use href="#tidal-line" stroke="#D4EFCF" stroke-width=".14"/><use href="#tidal-line" y=".31" stroke="#B0DAC2" stroke-width=".075"/><use href="#tidal-line" y=".89" stroke="#81C8B9" stroke-width=".085"/></g>
  </g></g>
  <g transform="translate(1 12.02) scale(.9 .86)"><g class="part" style="--phase:.43">
    <use href="#tidal-fill" fill="#65AFA8"/><use href="#tidal-line" fill="none" stroke="#B9DBC2" stroke-width=".13"/><use href="#tidal-line" y=".5" fill="none" stroke="#9BCBB7" stroke-width=".085"/>
  </g></g>
  <g transform="translate(5 13.72) scale(1.42 .96)"><g class="part" style="--phase:.12">
    <use href="#tidal-fill" fill="#17485E"/><g fill="none"><use href="#tidal-line" stroke="#D6E9C9" stroke-width=".17"/><use href="#tidal-line" y=".27" stroke="#9AD0BD" stroke-width=".09"/><use href="#tidal-line" y=".58" stroke="#70ABAE" stroke-width=".09"/><use href="#tidal-line" y="1.2" stroke="#528997" stroke-width=".085"/></g>
  </g></g>
</g>"##;

pub(super) const METEORS: &str = r##"
<defs>
  <clipPath id="meteor-frame"><path d="M0 0h24v13.5H0z"/></clipPath>
  <linearGradient id="meteor-sky" x1=".3" x2=".68" y2="1"><stop stop-color="#201B3D"/><stop offset=".42" stop-color="#403350"/><stop offset=".74" stop-color="#865360"/><stop offset="1" stop-color="#DF936F"/></linearGradient>
  <g id="meteor-bolt">
    <path d="M-.2.03.12-.26 6.18-2.89.38.18Z" fill="#E5928B"/>
    <path d="M-.23.06.04-.12 5.03-2.32.22.24Z" fill="currentColor"/>
    <circle r=".165" fill="#FFF1C1"/>
    <path d="m-.3.1-.28.13m1.33-.97.28-.13m1.14-.55.42-.17" stroke="currentColor" stroke-width=".07" fill="none"/>
  </g>
</defs>
<g clip-path="url(#meteor-frame)" stroke="none">
  <path d="M0 0h24v13.5H0z" fill="url(#meteor-sky)"/>
  <g fill="#FFE6C9"><circle cx="2" cy="1.21" r=".06"/><circle cx="3.82" cy="3.78" r=".045"/><circle cx="5.6" cy="1.65" r=".055"/><circle cx="8.7" cy=".99" r=".04"/><circle cx="10.12" cy="2.31" r=".068"/><circle cx="14.15" cy="1.41" r=".052"/><circle cx="16.75" cy="3.06" r=".045"/><circle cx="19.42" cy=".83" r=".052"/><circle cx="22.11" cy="3.26" r=".075"/><circle cx="21.23" cy="5.09" r=".045"/><path d="m3.03 2.31.075.29.29.075-.29.07-.075.29-.07-.29-.29-.07.29-.075Zm12.62 2.14.045.19.19.05-.19.045-.045.19-.05-.19-.19-.045.19-.05Z"/></g>
  <path d="M20.65 1.37a.95.95 0 1 1-1.25 1.25 1.1 1.1 0 0 0 1.25-1.25Z" fill="#F6D6A4"/>
  <g transform="translate(8.45 4.76)"><use class="part" href="#meteor-bolt"/></g>
  <g transform="translate(14.6 3.87) scale(.58)"><use class="part" style="--phase:.34" href="#meteor-bolt"/></g>
  <g transform="translate(18.34 6.58) scale(.78)"><use class="part" style="--phase:.62" href="#meteor-bolt"/></g>
  <path d="m0 8.65 2.84-.11 1.91.51 2.18-.09 1.63.58 2.43-.41 1.09-.01.44-1.44 1.16-.08.43 1.35.74.13.7-2.09h1.13l.49 2.04 2.73.16 2.7-.69L24 8v5.5H0Z" fill="#AA7375"/>
  <path d="m11.94 10.73 1.67-.96 1.94-.04 1.21-.82 1.33-.06.42-1.67.85-.1.36 1.74 1.48-.23.61-1.19L24 7.07v6.43H11.64Z" fill="#77515E"/>
  <path d="m0 6.66 2.52-.11.66.48.16 1.53.94.13.31.93 1.87.28.79 1.1 2.27.41 1.39 2.09H0Z" fill="#4B3A50"/>
  <path d="m0 6.65 2.52-.1.65.48-1.58-.06L0 7.22Zm.61 1.29 2.01-.2.23.19-1.48.27Zm.75 1.18 2.24-.19.44.28-1.89.19Zm13.94 1.43 4.32-.68-1.23.48-3.97.62Z" fill="#D59178"/>
  <path d="m0 10.84 2.37-.45 1.23.52 1.45-.09 1.81 1.15 3.53.13 2.37.95 3.19-.24 2.08-.98 2.22-.12 1.27-1.02L24 10.3v3.2H0Z" fill="#302A40"/>
</g>"##;
