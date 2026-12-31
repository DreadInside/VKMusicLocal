/* VK Music Local — веб-интерфейс: библиотека, альбомы, плеер. Без внешних зависимостей. */
(function () {
  'use strict';

  // Android-клиент (WebView) представляется в User-Agent как VKMusicClient.
  // В нём недоступны действия с файлами на ПК (проводник) и правка метаданных.
  var IS_CLIENT = /VKMusicClient/i.test(navigator.userAgent);
  if (IS_CLIENT) document.documentElement.classList.add('android-client');

  // ---------- Дополнительные иконки и утилиты ----------

  Object.assign(window.ICONS, {
    download: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M19 9h-4V3H9v6H5l7 7 7-7zM5 18v2h14v-2H5z"/></svg>',
    upload: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M9 16h6v-6h4l-7-7-7 7h4zm-4 2h14v2H5z"/></svg>',
    refresh: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M17.65 6.35A7.96 7.96 0 0 0 12 4a8 8 0 1 0 7.73 10h-2.08A6 6 0 1 1 12 6c1.66 0 3.14.69 4.22 1.78L13 11h7V4l-2.35 2.35z"/></svg>',
    chevron_right: '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M9.3 5.3a1 1 0 0 1 1.4 0l5 5a1 1 0 0 1 0 1.4l-5 5a1 1 0 0 1-1.4-1.4l4.3-4.3-4.3-4.3a1 1 0 0 1 0-1.4z"/></svg>',
    "tp_prev": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M10 13.166V16.5a1 1 0 1 1-2 0v-9a1 1 0 0 1 2 0v3.335l8.149-4.67C18.97 5.696 20 6.285 20 7.228v9.546c0 .943-1.029 1.532-1.851 1.061z\"></path></svg>",
    "tp_next": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M14 10.835V7.5a1 1 0 1 1 2 0v9a1 1 0 0 1-2 0v-3.334l-8.149 4.668C5.03 18.305 4 17.716 4 16.774V7.226c0-.943 1.029-1.533 1.851-1.061z\"></path></svg>",
    "tp_shuffle": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><g fill=\"currentColor\"><path fill=\"currentColor\" d=\"M2.896 6.1a.9.9 0 0 0 0 1.8c2.631 0 4.501 1.612 6.384 3.705-1.007 1.183-1.951 2.278-2.973 3.107C5.23 15.586 4.14 16.1 2.901 16.1a.9.9 0 0 0 0 1.8c1.791 0 3.27-.76 4.54-1.79 1.097-.89 2.094-2.03 3.035-3.133.952 1.11 1.951 2.264 3.049 3.158 1.248 1.017 2.7 1.765 4.475 1.765h.927l-.563.564a.9.9 0 1 0 1.272 1.272l2.1-2.1a.9.9 0 0 0 0-1.272l-2.1-2.1a.9.9 0 1 0-1.272 1.272l.563.564H18c-1.224 0-2.286-.502-3.338-1.36-.997-.812-1.917-1.883-2.92-3.052l-.237-.275C9.396 8.962 6.865 6.1 2.896 6.1\"></path><path fill=\"currentColor\" d=\"M12.318 8.408C13.805 7.16 15.701 6.1 18 6.1h.927l-.563-.564a.9.9 0 1 1 1.272-1.272l2.1 2.1a.9.9 0 0 1 0 1.272l-2.1 2.1a.9.9 0 0 1-1.272-1.272l.563-.564H18c-1.717 0-3.215.787-4.524 1.886a.9.9 0 1 1-1.158-1.378\"></path></g></svg>",
    "tp_repeat": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><g fill=\"currentColor\"><path fill=\"currentColor\" d=\"M2.005 12c0-3.258 2.642-5.9 5.902-5.9h10.026l-.564-.564a.9.9 0 1 1 1.273-1.272l2.1 2.1a.9.9 0 0 1 0 1.272l-2.1 2.1a.9.9 0 0 1-1.273-1.272l.564-.564H7.907A4.1 4.1 0 0 0 3.805 12v.097a.9.9 0 0 1-1.8 0zM21.104 11.003a.9.9 0 0 1 .9.9V12c0 3.258-2.642 5.9-5.901 5.9H6.074l.564.564a.9.9 0 1 1-1.273 1.272l-2.101-2.1a.9.9 0 0 1 0-1.272l2.1-2.1a.9.9 0 0 1 1.274 1.272l-.564.564h10.029a4.1 4.1 0 0 0 4.101-4.1v-.097a.9.9 0 0 1 .9-.9\"></path></g></svg>",
    "tp_repeat_one": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><g fill=\"currentColor\"><path fill=\"currentColor\" d=\"M2.005 12c0-3.258 2.642-5.9 5.902-5.9h10.026l-.564-.564a.9.9 0 1 1 1.273-1.272l2.1 2.1a.9.9 0 0 1 0 1.272l-2.1 2.1a.9.9 0 0 1-1.273-1.272l.564-.564H7.907A4.1 4.1 0 0 0 3.805 12v.097a.9.9 0 0 1-1.8 0zM21.104 11.003a.9.9 0 0 1 .9.9V12c0 3.258-2.642 5.9-5.901 5.9H6.074l.564.564a.9.9 0 1 1-1.273 1.272l-2.101-2.1a.9.9 0 0 1 0-1.272l2.1-2.1a.9.9 0 0 1 1.274 1.272l-.564.564h10.029a4.1 4.1 0 0 0 4.101-4.1v-.097a.9.9 0 0 1 .9-.9\"></path></g><path d=\"M11.4 10.2 12.9 8.95v5.8\" stroke=\"currentColor\" stroke-width=\"1.6\" stroke-linecap=\"round\" stroke-linejoin=\"round\"></path></svg>",
    "tp_play": "<svg viewBox=\"0 0 28 28\" fill=\"none\"><path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M28 14c0 7.732-6.268 14-14 14S0 21.732 0 14 6.268 0 14 0s14 6.268 14 14m-8.976.868c.635-.384.635-1.354 0-1.737l-6.612-3.998c-.63-.38-1.412.1-1.412.868v7.996c0 .768.783 1.249 1.412.868z\" clip-rule=\"evenodd\"></path></svg>",
    "tp_pause": "<svg viewBox=\"0 0 28 28\" fill=\"none\"><path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M28 14c0 7.732-6.268 14-14 14S0 21.732 0 14 6.268 0 14 0s14 6.268 14 14M10 9.6a.6.6 0 0 1 .6-.6h1.8a.6.6 0 0 1 .6.6v8.8a.6.6 0 0 1-.6.6h-1.8a.6.6 0 0 1-.6-.6zm5 0a.6.6 0 0 1 .6-.6h1.8a.6.6 0 0 1 .6.6v8.8a.6.6 0 0 1-.6.6h-1.8a.6.6 0 0 1-.6-.6z\" clip-rule=\"evenodd\"></path></svg>",
    "tp_check": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M20.736 5.664a.9.9 0 0 1 0 1.272l-11.1 11.1a.9.9 0 0 1-1.272 0l-5.1-5.1a.9.9 0 0 1 1.272-1.272L9 16.127 19.464 5.664a.9.9 0 0 1 1.272 0\" clip-rule=\"evenodd\"></path></svg>",
    "tp_dislike": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><path fill=\"currentColor\" d=\"M20.1 3a.9.9 0 0 0-.9.9v10.2a.9.9 0 1 0 1.8 0V3.9a.9.9 0 0 0-.9-.9m-7.233 19a2.87 2.87 0 0 0 2.58-1.618l2.064-4.265A4.9 4.9 0 0 0 18 13.983V6.9A3.9 3.9 0 0 0 14.1 3H8.19a3.9 3.9 0 0 0-3.658 2.55l-2.287 6.2c-.94 2.547.945 5.25 3.66 5.25H10v2.133A2.867 2.867 0 0 0 12.867 22m.96-2.402a1.067 1.067 0 0 1-2.027-.465v-2.739c0-.66-.535-1.194-1.194-1.194H5.904a2.1 2.1 0 0 1-1.97-2.827l2.287-6.2A2.1 2.1 0 0 1 8.19 4.8h5.91c1.16 0 2.1.94 2.1 2.1v7.083a3.1 3.1 0 0 1-.31 1.35z\" clip-rule=\"evenodd\"></path></svg>",
    "tp_waves": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><g fill=\"currentColor\"><path fill=\"currentColor\" d=\"M18.094 5.237a.9.9 0 0 1 1.271.048l.03.033A9.84 9.84 0 0 1 22 11.994a9.84 9.84 0 0 1-2.64 6.716.9.9 0 0 1-1.32-1.226 8.04 8.04 0 0 0 2.16-5.49 8.04 8.04 0 0 0-2.13-5.458l-.024-.027a.9.9 0 0 1 .048-1.272M14.267 7.46a.9.9 0 0 1 1.272.007C16.69 8.627 17.4 10.23 17.4 12s-.71 3.373-1.86 4.533a.9.9 0 0 1-1.278-1.266c.827-.836 1.339-1.99 1.339-3.267s-.512-2.431-1.34-3.267a.9.9 0 0 1 .007-1.272M2.769 18.302c1.758 1.77 5.144.016 5.144-3.315v-4.718l2.2-.59.193-.06A2.56 2.56 0 0 0 12 7.208V5.714l-.008-.111a.707.707 0 0 0-.854-.582c-1.256.285-2.133.501-2.647.653l-.245.076c-1.253.42-2.133 1.405-2.113 2.771l-.002 4.78c-3.657.182-5.182 3.17-3.362 5.001\"></path></g></svg>",
    "tp_lyrics": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><g fill=\"currentColor\"><path fill=\"currentColor\" d=\"M7.1 6.8h1.8v11.3a.9.9 0 1 1-1.8 0zM2 5.9a.9.9 0 0 1 .9-.9h10.2a.9.9 0 1 1 0 1.8H2.9a.9.9 0 0 1-.9-.9M12 9.9a.9.9 0 0 1 .9-.9h8.2a.9.9 0 1 1 0 1.8h-8.2a.9.9 0 0 1-.9-.9\"></path><path fill=\"currentColor\" d=\"M16.1 10.796h1.8V18.1a.9.9 0 1 1-1.8 0z\"></path></g></svg>",
    "tp_volume": "<svg viewBox=\"0 0 20 20\" fill=\"none\"><path fill=\"currentColor\" d=\"M11.542 3.333c.751 0 1.458.579 1.458 1.408v10.518c0 .83-.707 1.408-1.458 1.408A2.53 2.53 0 0 1 9.822 16L6.29 12.723H4.783C3.852 12.722 3 12.01 3 11.014V8.987c0-.996.852-1.71 1.783-1.71h1.506L9.822 4a2.53 2.53 0 0 1 1.72-.666M11.5 4.834c-.256.01-.49.109-.657.264l-3.75 3.48a.75.75 0 0 1-.51.2h-1.8c-.116 0-.283.07-.283.209v2.027c0 .137.167.208.283.208h1.8a.75.75 0 0 1 .51.2l3.75 3.48c.167.156.401.254.657.264zm6.115.387C18.881 6.493 19.667 8.16 19.667 10s-.786 3.507-2.052 4.779a.75.75 0 1 1-1.063-1.058c1.022-1.028 1.615-2.326 1.615-3.721s-.593-2.693-1.615-3.72a.75.75 0 1 1 1.063-1.059m-2.126 2.544c.522.616.844 1.387.844 2.235s-.322 1.619-.844 2.235a.75.75 0 0 1-1.145-.97c.32-.376.49-.811.49-1.265s-.17-.889-.49-1.265a.75.75 0 0 1 1.145-.97\"></path></svg>",
    "tp_cast": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><path fill=\"currentColor\" d=\"M5.491 3.698a1 1 0 0 1-.033 1.414l-.033.03-.02.02A9.47 9.47 0 0 0 2.5 12a9.47 9.47 0 0 0 2.935 6.867 1 1 0 1 1-1.383 1.445A11.47 11.47 0 0 1 .5 12c0-3.163 1.284-6.123 3.516-8.276l.026-.025.035-.034a1 1 0 0 1 1.414.033m13.018 0a1 1 0 0 1 1.414-.033l.035.034.026.025A11.47 11.47 0 0 1 23.5 12c0 3.18-1.299 6.157-3.552 8.312a1 1 0 1 1-1.383-1.446A9.47 9.47 0 0 0 21.5 12a9.47 9.47 0 0 0-2.904-6.837l-.021-.02-.033-.031a1 1 0 0 1-.033-1.414M8.838 7.094a1 1 0 0 1-.057 1.413A4.73 4.73 0 0 0 7.25 12c0 1.345.56 2.598 1.53 3.492a1 1 0 0 1-1.356 1.47A6.73 6.73 0 0 1 5.25 12c0-1.91.799-3.694 2.175-4.963a1 1 0 0 1 1.413.057m6.324 0a1 1 0 0 1 1.413-.057A6.73 6.73 0 0 1 18.75 12c0 1.91-.798 3.693-2.174 4.962a1 1 0 1 1-1.356-1.47A4.73 4.73 0 0 0 16.75 12c0-1.345-.56-2.598-1.53-3.493a1 1 0 0 1-.058-1.413M12 9.75a2.25 2.25 0 1 1 0 4.5 2.25 2.25 0 0 1 0-4.5\"></path></svg>",
    "tp_share": "<svg viewBox=\"0 0 24 24\" fill=\"none\"><path fill=\"currentColor\" d=\"M11.997 3.725A2.15 2.15 0 0 0 10 5.87l-.001 2.117-.02.005a9.904 9.904 0 0 0-7.827 10.721c.083.811 1.116 1.103 1.611.455l.187-.237a9.08 9.08 0 0 1 5.836-3.265l.213-.026.001 2.494a2.15 2.15 0 0 0 3.476 1.692l7.824-6.132q.206-.161.366-.366a2.15 2.15 0 0 0-.366-3.018l-7.824-6.132a2.15 2.15 0 0 0-1.326-.458zm.153 1.795a.35.35 0 0 1 .216.075l7.824 6.132a.35.35 0 0 1 0 .55l-7.824 6.133a.35.35 0 0 1-.566-.276l-.001-3.447a.9.9 0 0 0-.915-.9l-.233.004-.342.016a10.9 10.9 0 0 0-6.119 2.366l-.174.144.024-.135a8.1 8.1 0 0 1 6.968-6.537.9.9 0 0 0 .791-.893L11.8 5.87a.35.35 0 0 1 .35-.35\"></path></svg>",
    "tr_waves": "<svg viewBox=\"0 0 20 20\" fill=\"none\"><path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M15.254 4.192a.75.75 0 0 1 1.059.057l.025.028a8.58 8.58 0 0 1 2.162 5.72c0 2.218-.83 4.24-2.192 5.755a.75.75 0 1 1-1.116-1.004A7.08 7.08 0 0 0 17 9.998a7.08 7.08 0 0 0-1.783-4.724l-.02-.023a.75.75 0 0 1 .057-1.059\" clip-rule=\"evenodd\"></path><path fill=\"currentColor\" fill-rule=\"evenodd\" d=\"M12.192 6.25a.75.75 0 0 1 1.059-.058C14.319 7.15 15 8.496 15 10s-.681 2.85-1.75 3.808a.75.75 0 0 1-1.001-1.116c.786-.705 1.251-1.658 1.251-2.692s-.465-1.987-1.251-2.692a.75.75 0 0 1-.057-1.059Z\" clip-rule=\"evenodd\"></path><path fill=\"currentColor\" d=\"M6.822 12.557c0 2.855-3.048 4.359-4.63 2.842-1.638-1.569-.265-4.13 3.026-4.287l.001-4.096C5.202 5.845 5.994 5 7.121 4.64l.22-.066c.464-.13 1.253-.315 2.383-.56.365-.079.713.158.768.499l.008.095v1.28c0 .936-.617 1.76-1.525 2.068l-.173.051-1.98.506z\"></path></svg>",
    "tr_dots": "<svg viewBox=\"0 0 20 20\" fill=\"none\"><path fill=\"currentColor\" d=\"M15 8.5a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3m-5 0a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3m-5 0a1.5 1.5 0 1 1 0 3 1.5 1.5 0 0 1 0-3\"></path></svg>",
    "ovl_pause": "<svg viewBox=\"0 0 20 20\" fill=\"none\"><g fill=\"currentColor\"><path fill=\"currentColor\" d=\"M5 5.6c0-.56 0-.84.109-1.054a1 1 0 0 1 .437-.437C5.76 4 6.04 4 6.6 4h.8c.56 0 .84 0 1.054.109a1 1 0 0 1 .437.437C9 4.76 9 5.04 9 5.6v8.8c0 .56 0 .84-.109 1.054a1 1 0 0 1-.437.437C8.24 16 7.96 16 7.4 16h-.8c-.56 0-.84 0-1.054-.109a1 1 0 0 1-.437-.437C5 15.24 5 14.96 5 14.4zM11 5.6c0-.56 0-.84.109-1.054a1 1 0 0 1 .437-.437C11.76 4 12.04 4 12.6 4h.8c.56 0 .84 0 1.054.109a1 1 0 0 1 .437.437C15 4.76 15 5.04 15 5.6v8.8c0 .56 0 .84-.109 1.054a1 1 0 0 1-.437.437C14.24 16 13.96 16 13.4 16h-.8c-.56 0-.84 0-1.054-.109a1 1 0 0 1-.437-.437C11 15.24 11 14.96 11 14.4z\"></path></g></svg>",
    "ovl_play": "<svg viewBox=\"0 0 20 20\" fill=\"none\"><path fill=\"currentColor\" d=\"M16.149 9.135a1.005 1.005 0 0 1 0 1.74l-8.644 4.994A1.003 1.003 0 0 1 6 14.999V5.01c0-.773.836-1.256 1.505-.87z\"></path></svg>"
  });

  var ic = function (name, cls) { return window.icon(name, 'svg-ico' + (cls ? ' ' + cls : '')); };
  // Шестерёнка настроек (для кнопки в Android-клиенте).
  window.ICONS.settings = '<svg viewBox="0 0 24 24" fill="currentColor"><path d="M19.14 12.94c.04-.31.06-.63.06-.94s-.02-.63-.06-.94l2.03-1.58a.5.5 0 0 0 .12-.64l-1.92-3.32a.5.5 0 0 0-.61-.22l-2.39.96a7.03 7.03 0 0 0-1.63-.94l-.36-2.54a.5.5 0 0 0-.5-.42h-3.84a.5.5 0 0 0-.5.42l-.36 2.54c-.59.24-1.13.56-1.63.94l-2.39-.96a.5.5 0 0 0-.61.22L2.74 8.84a.5.5 0 0 0 .12.64l2.03 1.58c-.04.31-.06.63-.06.94s.02.63.06.94l-2.03 1.58a.5.5 0 0 0-.12.64l1.92 3.32c.14.25.44.35.7.22l2.39-.96c.5.38 1.04.7 1.63.94l.36 2.54c.05.24.25.42.5.42h3.84c.25 0 .46-.18.5-.42l.36-2.54c.59-.24 1.13-.56 1.63-.94l2.39.96c.26.13.56.03.7-.22l1.92-3.32a.5.5 0 0 0-.12-.64l-2.03-1.58zM12 15.5A3.5 3.5 0 1 1 12 8.5a3.5 3.5 0 0 1 0 7z"/></svg>';
  var $ = function (sel, root) { return (root || document).querySelector(sel); };
  var $$ = function (sel, root) { return Array.prototype.slice.call((root || document).querySelectorAll(sel)); };

  function esc(s) {
    return String(s == null ? '' : s)
      .replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;')
      .replace(/"/g, '&quot;').replace(/'/g, '&#39;');
  }

  function fmtTime(sec) {
    sec = Math.max(0, Math.floor(Number(sec) || 0));
    var m = Math.floor(sec / 60), s = sec % 60;
    return m + ':' + (s < 10 ? '0' : '') + s;
  }

  function fmtTotal(sec) {
    sec = Math.max(0, Math.round(Number(sec) || 0));
    if (sec < 60) return sec + ' с';
    var m = Math.round(sec / 60);
    if (m < 60) return m + ' мин';
    var h = Math.floor(m / 60);
    return h + ' ч ' + (m % 60) + ' мин';
  }

  function plural(n, one, few, many) {
    var a = Math.abs(n) % 100, b = a % 10;
    if (a > 10 && a < 20) return many;
    if (b > 1 && b < 5) return few;
    if (b === 1) return one;
    return many;
  }

  function shuffleArray(arr) {
    var a = arr.slice();
    for (var i = a.length - 1; i > 0; i--) {
      var j = Math.floor(Math.random() * (i + 1));
      var t = a[i]; a[i] = a[j]; a[j] = t;
    }
    return a;
  }

  var GRADIENTS = [
    'linear-gradient(135deg,#7f7fd5 0%,#86a8e7 55%,#91eae4 100%)',
    'linear-gradient(135deg,#2193b0 0%,#6dd5ed 100%)',
    'linear-gradient(135deg,#ee9ca7 0%,#ffdde1 100%)',
    'linear-gradient(135deg,#f7971e 0%,#ffd200 100%)',
    'linear-gradient(135deg,#56ab2f 0%,#a8e063 100%)',
    'linear-gradient(135deg,#ff512f 0%,#dd2476 100%)',
    'linear-gradient(135deg,#396afc 0%,#2948ff 100%)',
    'linear-gradient(135deg,#11998e 0%,#38ef7d 100%)',
    'linear-gradient(135deg,#8e2de2 0%,#4a00e0 100%)',
    'linear-gradient(135deg,#f857a6 0%,#ff5858 100%)',
    'linear-gradient(135deg,#00b09b 0%,#96c93d 100%)',
    'linear-gradient(135deg,#d66d75 0%,#e29587 100%)'
  ];

  function seedGrad(seed) {
    var s = String(seed || 'x'), h = 0;
    for (var i = 0; i < s.length; i++) h = (h * 31 + s.charCodeAt(i)) >>> 0;
    return GRADIENTS[h % GRADIENTS.length];
  }

  function fallbackHtml(seed, iconName) {
    iconName = iconName || 'note';
    var icn = iconName === 'album' ? (window.ICONS.album || window.ICONS.note_music) : window.ICONS[iconName] || window.ICONS.note_music;
    icn = icn.replace('<svg', '<svg class="svg-ico"');
    return '<div class="cover-fallback" style="background:' + seedGrad(seed) + '">' + icn + '</div>';
  }

  function coverInner(t) {
    if (t.cover && t.cover.kind !== 'none') return '<img src="/api/cover/' + t.id + '" alt="" loading="lazy">';
    return fallbackHtml(t.id);
  }

  // ---------- Состояние ----------

  var SORT_LABELS = {
    'default': 'по умолчанию', 'title': 'по названию', 'artist': 'по исполнителю',
    'duration': 'по длительности', 'album': 'по альбому', 'folders': 'по папкам'
  };
  var TABS = [
    { id: 'music', label: 'Моя музыка' },
    { id: 'overview', label: 'Обзор' }, { id: 'radio', label: 'Радио' }
  ];
  var STUB_INFO = {
    overview: { title: 'Обзор', text: 'В локальной версии этот раздел — заглушка. Вся ваша музыка собрана в разделе «Моя музыка».' },
    radio: { title: 'Радио', text: 'Радиостанции VK в локальную версию не входят: здесь играют только файлы из вашей папки.' }
  };

  var state = {
    loaded: false,
    loadError: null,
    loadingLib: true,
    tracks: [],
    byId: new Map(),
    albums: [],
    musicDir: '',
    version: '',
    q: '',
    sort: 'default',
    // Перемешанный порядок списка (кнопка «Перемешать все»): массив id треков.
    // Пока задан, список отображается в этом порядке, игнорируя сортировку;
    // сбрасывается при выборе любой сортировки в меню.
    listOrder: null,
    // Сортировка по папкам: свёрнутые секции (пути папок) и секции без зелёного флажка (не играют в общем списке).
    folderCollapsed: new Set(),
    folderOff: new Set(),
    tab: 'music',
    view: { type: 'library' },
    albumId: null,
    visibleIds: [],
    // плеер
    queue: [],
    queueOrigin: [],
    index: -1,
    currentId: null,
    playing: false,
    loading: false,
    pendingSeek: 0,
    shuffle: false,
    repeat: 'off',
    volume: 1,
    muted: false,
    draggingSeek: false,
    curTimeStr: '0:00',
    rowRatio: 0,
    rowSec: 0,
    rowDur: 0,
    // UI
    ctx: null,
    picker: null,
    confirm: null,
    rename: null,
    playerExpanded: false,
    detailsTrackId: null,
    detailsBusy: false,
    restored: false,
    lastRefreshAt: 0,
    // Полноэкранная панель Android-клиента (свайп от правого края): поиск и переход по номеру.
    clientPanelOpen: false,
    cpQuery: '',
    cpPos: '',
    // Android-клиент: связь с сервером, кэшированные треки и стартовый офлайн-режим.
    online: null,          // null — ещё неизвестно, true/false — связь есть/нет
    cachedIds: null,       // Set id треков, сохранённых в кэше
    offlineStart: false    // приложение открылось без сети: показываем только кэш
  };

  var audio = new Audio();
  audio.preload = 'metadata';
  var playToken = 0;

  var PREF_KEY = 'vkml.prefs.v1';
  function loadPrefs() {
    try {
      var p = JSON.parse(localStorage.getItem(PREF_KEY) || '{}') || {};
      if (typeof p.volume === 'number') state.volume = Math.min(1, Math.max(0, p.volume));
      if (typeof p.muted === 'boolean') state.muted = p.muted;
      if (typeof p.shuffle === 'boolean') state.shuffle = p.shuffle;
      if (typeof p.repeat === 'string' && ['off', 'all', 'one'].indexOf(p.repeat) >= 0) state.repeat = p.repeat;
      if (typeof p.sort === 'string' && SORT_LABELS[p.sort]) state.sort = p.sort;
      if (Array.isArray(p.folderOff)) state.folderOff = new Set(p.folderOff.filter(function (x) { return typeof x === 'string'; }));
      if (Array.isArray(p.folderCollapsed)) state.folderCollapsed = new Set(p.folderCollapsed.filter(function (x) { return typeof x === 'string'; }));
      state.prefsLastTrack = typeof p.lastTrackId === 'string' ? p.lastTrackId : null;
      state.prefsPos = typeof p.pos === 'number' ? p.pos : 0;
    } catch (e) { /* ignore */ }
  }
  function savePrefs() {
    try {
      localStorage.setItem(PREF_KEY, JSON.stringify({
        volume: state.volume, muted: state.muted, shuffle: state.shuffle, repeat: state.repeat,
        sort: state.sort, lastTrackId: state.currentId || state.prefsLastTrack || null,
        pos: state.currentId ? (audio.currentTime || 0) : (state.prefsPos || 0),
        folderOff: Array.from(state.folderOff), folderCollapsed: Array.from(state.folderCollapsed)
      }));
    } catch (e) { /* ignore */ }
  }

  // ---------- API ----------

  function api(path, opts) {
    return fetch(path, opts || {}).then(function (r) {
      var ct = r.headers.get('content-type') || '';
      var parse = ct.indexOf('json') >= 0 ? r.json() : r.text();
      return parse.then(function (data) {
        if (!r.ok) {
          var msg = (data && data.error) ? data.error : ('Ошибка сервера (' + r.status + ')');
          var err = new Error(msg);
          err.status = r.status;
          throw err;
        }
        return data;
      });
    });
  }

  function loadLibrary(opts) {
    opts = opts || {};
    if (!opts.silent) { state.loadingLib = true; if (state.loaded) { /* оставляем старые данные, чтобы не мигало */ } }
    return api('/api/library').then(function (data) {
      applyLibrary(data);
      state.loadError = null;
      state.loadingLib = false;
      state.loaded = true;
      state.lastRefreshAt = Date.now();
      if (!opts.silent) renderAll(); else renderAllKeepingInputs();
    }).catch(function (err) {
      state.loadingLib = false;
      if (!state.loaded) {
        state.loadError = err.message || 'Нет связи с сервером';
        renderContent();
      } else if (!opts.silent) {
        toast('Не удалось обновить библиотеку: ' + err.message);
      }
    });
  }

  function applyLibrary(data) {
    state.tracks = data.tracks || [];
    state.byId = new Map();
    state.tracks.forEach(function (t) { state.byId.set(t.id, t); });
    state.albums = data.albums || [];
    state.musicDir = data.music_dir || '';
    state.errors = data.errors || [];
    state.version = (data.scanned_at || 0) + ':' + (data.scan_duration_ms || 0);
    if (IS_CLIENT) state.offlineStart = !!data.offline_filtered;
    if (state.albumId && !state.albums.some(function (a) { return a.id === state.albumId; })) {
      state.albumId = null;
      if (state.view.type === 'album') state.view = { type: 'library' };
    }
    if (!state.restored) {
      state.restored = true;
      restoreLastTrack();
    } else {
      reconcilePlayer();
    }
  }

  function pollVersion() {
    if (document.hidden) return;
    api('/api/version').then(function (v) {
      var ver = (v.scanned_at || 0) + ':' + (v.scan_duration_ms || 0);
      if (ver !== state.version && !state.loadingLib) loadLibrary({ silent: true });
    }).catch(function () { /* сервер мог перезапускаться */ });
  }

  // ---------- Android-клиент: связь с сервером и офлайн-режим ----------

  function isClientOffline() { return IS_CLIENT && state.online === false; }
  function isTrackCached(id) { return !!(state.cachedIds && state.cachedIds.has(id)); }
  function isTrackPlayable(id) { return !isClientOffline() || isTrackCached(id); }
  function offlineToast() { toast('Трек недоступен без сети — он не сохранён в кэш'); }

  function refreshOnlineClasses() {
    var on = state.online === true;
    document.documentElement.classList.toggle('online', on);
    document.documentElement.classList.toggle('offline', IS_CLIENT && state.online === false);
  }

  function updateOfflineRows() {
    // Связь пропала в процессе работы: некэшированные строки покрываются тёмно-серым полем и становятся неактивными.
    var off = isClientOffline();
    $$('.track-row[data-id]').forEach(function (row) {
      row.classList.toggle('off-nocache', off && !isTrackCached(row.dataset.id));
    });
  }

  function applyStatus(st) {
    if (!st || typeof st !== 'object') return false;
    var wasOffline = state.online === false;
    var prevCached = state.cachedIds;
    var ids = Array.isArray(st.cached_ids) ? st.cached_ids : [];
    var set = new Set(ids);
    var same = !!prevCached && prevCached.size === set.size;
    if (same) { set.forEach(function (id) { if (!prevCached.has(id)) same = false; }); }
    var wasOfflineStart = state.offlineStart;
    state.cachedIds = set;
    state.online = st.online === true;
    refreshOnlineClasses();
    if (!same || wasOffline !== (state.online === false)) updateOfflineRows();
    if (state.online && (wasOfflineStart || wasOffline)) {
      // Связь появилась: загружаем полную библиотеку (а не только кэш, показанный при стартовом офлайне).
      loadLibrary({ silent: state.loaded });
    }
    return true;
  }

  function pollStatus() {
    if (!IS_CLIENT) return;
    api('/api/status').then(function (st) {
      applyStatus(st);
    }).catch(function () { /* локальный прокси недоступен — оставляем прежнее состояние */ });
  }

  // ---------- Восстановление и сверка состояния плеера ----------

  function restoreLastTrack() {
    var id = state.prefsLastTrack;
    if (!id || !state.byId.has(id)) { renderTransport(); updateProgress(); return; }
    var ids = state.tracks.map(function (t) { return t.id; });
    state.queueOrigin = ids;
    state.queue = ids.slice();
    state.index = ids.indexOf(id);
    var t = state.byId.get(id);
    state.currentId = id;
    state.pendingSeek = state.prefsPos || 0;
    audio.src = '/api/stream/' + id;
    state.playing = false;
    updateNowPlaying();
    updateProgress(0, t.duration_ms / 1000);
  }

  function reconcilePlayer() {
    // После пересканирования: убираем исчезнувшие треки из очереди, обновляем ссылки.
    function keep(id) { return state.byId.has(id); }
    state.queueOrigin = state.queueOrigin.filter(keep);
    var cur = state.currentId;
    state.queue = state.queue.filter(keep);
    if (cur && state.byId.has(cur)) {
      state.index = state.queue.indexOf(cur);
      if (state.index < 0) { state.queue.splice(Math.min(Math.max(0, state.index), state.queue.length), 0, cur); state.index = state.queue.indexOf(cur); }
    } else if (cur) {
      // Текущий трек исчез.
      state.currentId = null; state.playing = false; state.index = -1;
      audio.pause(); audio.removeAttribute('src'); audio.load();
      updateNowPlaying(); renderTransport(); updateProgress(0, 0);
    }
  }

  // ---------- Навигация и вёрстка ----------

  var content = $('#content');

  function renderAll() {
    renderChrome();
    renderContent();
    updateNowPlaying(true);
  }

  function renderAllKeepingInputs() {
    var active = document.activeElement;
    var keepId = active && active.id;
    var selStart = null, selEnd = null;
    if (keepId && (active.tagName === 'INPUT' || active.tagName === 'TEXTAREA')) {
      try { selStart = active.selectionStart; selEnd = active.selectionEnd; } catch (e) { /* ignore */ }
    }
    renderChrome();
    renderContent();
    if (keepId) {
      var el = document.getElementById(keepId);
      if (el) {
        el.focus();
        try { if (selStart != null) el.setSelectionRange(selStart, selEnd); } catch (e) { /* ignore */ }
      }
    }
    updateRowsPlaying();
  }

  function renderChrome() {
    $('#pShuffle').innerHTML = ic('tp_shuffle');
    $('#pPrev').innerHTML = ic('tp_prev');
    $('#pNext').innerHTML = ic('tp_next');
    $('#tpLike').innerHTML = ic('tp_check');
    $('#tpDislike').innerHTML = ic('tp_dislike');
    $('#tpWaves').innerHTML = ic('tp_waves');
    $('#tpLyrics').innerHTML = ic('tp_lyrics');
    $('#tpCast').innerHTML = ic('tp_cast');
    $('#tpShare').innerHTML = ic('tp_share');
    syncSearchInputs();
    renderTransport();
    renderProgressDom();
  }

  function syncSearchInputs() {
    var b = $('#mSearchInput');
    if (b && b.value !== state.q) b.value = state.q;
    var bc = $('#mSearchClear');
    if (bc) bc.hidden = !state.q;
  }

  function goLibrary(tab) {
    if (tab) state.tab = tab;
    state.view = { type: 'library' };
    state.albumId = null;
    if (location.hash && location.hash !== '#/') history.replaceState(null, '', location.pathname + location.search);
    renderContent();
  }

  function openAlbum(id) {
    var a = state.albums.find(function (x) { return x.id === id; });
    if (!a) { toast('Альбом не найден'); return; }
    state.view = { type: 'album' };
    state.albumId = id;
    if (location.hash !== '#/album/' + id) history.replaceState(null, '', '#/album/' + id);
    renderContent();
    window.scrollTo(0, 0);
  }

  function openAlbumsIndex() {
    state.view = { type: 'albums' };
    state.albumId = null;
    renderContent();
    window.scrollTo(0, 0);
  }

  function applyHash() {
    var m = /^#\/album\/([0-9a-f]+)$/.exec(location.hash || '');
    if (m && state.albums.some(function (a) { return a.id === m[1]; })) {
      state.view = { type: 'album' }; state.albumId = m[1];
    } else if (state.view.type === 'album') {
      state.view = { type: 'library' }; state.albumId = null;
    }
    renderContent();
  }

  // ---------- Контент: библиотека ----------

  function renderContent() {
    if (!state.loaded) {
      if (state.loadError) {
        content.innerHTML = '<section class="card section-card"><div class="empty"><div class="empty-ico">' + ic('info') + '</div>' +
          '<div class="empty-title">Нет связи с сервером</div><div class="empty-text">' + esc(state.loadError) +
          '<br>Проверьте, что приложение VK Music Local запущено, и обновите страницу.</div>' +
          '<div style="margin-top:16px"><button class="btn-primary" id="retryLoad">Повторить</button></div></div></section>';
      } else {
        content.innerHTML = '<section class="card section-card"><div class="empty"><div class="empty-ico">' + ic('note_music') + '</div>' +
          '<div class="empty-title">Загрузка библиотеки…</div><div class="empty-text">Секунду…</div></div></section>';
      }
      return;
    }
    if (state.view.type === 'album') { renderAlbumView(); return; }
    if (state.view.type === 'albums') { renderAlbumsIndexView(); return; }
    if (state.tab !== 'music') { renderStubView(state.tab); return; }
    renderLibraryView();
  }

  function toolbarHtml() {
    var tabsHtml = '';
    var activeTab = TABS.some(function (t) { return t.id === state.tab; }) ? state.tab : 'music';
    TABS.forEach(function (t) {
      tabsHtml += '<button class="tab' + (t.id === activeTab ? ' active' : '') + '" data-tab="' + t.id + '">' + esc(t.label) + '</button>';
    });
    return '<section class="card toolbar">' +
      '<div class="tabs-row">' + tabsHtml +
      '<div class="tabs-actions">' +
      '<button class="icon-btn" data-action="stub-share" title="Поделиться (заглушка)">' + ic('upload') + '</button>' +
      '<button class="icon-btn" data-action="open-sort" title="Сортировка треков">' + ic('sort') + '</button>' +
      '<button class="icon-btn" data-action="stub-download" title="Скачать (заглушка)">' + ic('download') + '</button>' +
      '</div></div>' +
      '<div class="msearch">' +
      '<span class="msearch-ico svg-ico">' + ic('search') + '</span>' +
      '<input id="mSearchInput" type="text" placeholder="Поиск музыки" autocomplete="off" spellcheck="false" aria-label="Поиск музыки">' +
      '<button class="msearch-clear svg-ico" id="mSearchClear" hidden title="Очистить">' + ic('clear') + '</button>' +
      '</div></section>';
  }

  function renderLibraryView() {
    content.innerHTML = toolbarHtml() +
      '<div id="albumsSection"></div>' +
      '<section class="card tracks-card" id="tracksCard">' +
      '<div class="section-head tracks-head">' +
      '<div class="section-title" id="tracksTitle">Треки</div>' +
      '<div class="tracks-actions">' +
      '<button class="btn-soft" id="btnFoldersAll" hidden title="Выделить все папки">' + ic('check') + '<span>Выделить все папки</span></button>' +
      '<div class="sort-wrap"><button class="sort-btn" id="sortBtn" title="Сортировка"><span id="sortLabel"></span>' + ic('chevron_down') + '</button></div>' +
      '</div></div>' +
      '<button class="shuffle-all" id="btnShuffleAll" title="Перемешать треки в списке и включить воспроизведение">' + ic('shuffle') + '<span>Перемешать все</span></button>' +
      '<div class="track-list" id="trackList"></div>' +
      '</section>';
    syncSearchInputs();
    renderLibrarySections();
  }

  function renderAlbumsSection() {
    var host = $('#albumsSection');
    if (!host) return;
    // Блок альбомов показывается всегда: кнопка «Создать альбом» теперь здесь, справа от слова «Альбомы».
    var cards = '';
    state.albums.slice(0, 12).forEach(function (a) { cards += albumCardHtml(a); });
    host.innerHTML = '<section class="card section-card albums-card"' + (state.albums.length ? '' : ' style="padding-bottom:16px"') + '>' +
      '<div class="section-head albums-head"><div class="section-title">Альбомы</div>' +
      '<button class="btn-soft albums-create" id="btnNewAlbum" title="Создать альбом из выбранных треков">' + ic('plus') + '<span>Создать альбом</span></button>' +
      (state.albums.length ? '<a href="#" class="section-link" data-action="albums-all">Показать все ' + ic('forward', 'section-link-arrow') + '</a>' : '') +
      '</div>' +
      (state.albums.length ? '<div class="carousel" id="albumsCarousel">' + cards + '</div>' : '') + '</section>';
  }

  function albumCardHtml(a) {
    var found = a.items.filter(function (i) { return !!i.track_id; }).length;
    var sub = a.items.length ? ('треков: ' + found + (found < a.items.length ? ' из ' + a.items.length : '')) : 'пустой альбом';
    var cover = a.has_cover
      ? '<img src="/api/albums/' + a.id + '/cover?v=' + encodeURIComponent(state.version) + '" alt="" loading="lazy">'
      : fallbackHtml(a.name, 'note_music');
    return '<div class="pl-card" data-album="' + a.id + '" title="' + esc(a.name) + '">' +
      '<div class="pl-cover" data-seed="' + esc(a.id) + '">' + cover +
      '<div class="pl-play" title="Играть альбом"><span class="play-circle">' + ic('play') + '</span></div></div>' +
      '<div class="pl-title">' + esc(a.name) + '</div>' +
      '<div class="pl-sub">' + esc(sub) + '</div></div>';
  }

  function visibleTracks() {
    var q = state.q.trim().toLowerCase();
    var list = state.tracks;
    if (q) {
      var parts = q.split(/\s+/);
      list = list.filter(function (t) {
        var hay = (t.title + ' ' + t.artist + ' ' + t.album + ' ' + t.folder).toLowerCase();
        for (var i = 0; i < parts.length; i++) if (hay.indexOf(parts[i]) < 0) return false;
        return true;
      });
    }
    if (state.sort !== 'default') {
      var col = state.sort;
      list = list.slice().sort(function (a, b) {
        if (col === 'duration') return (a.duration_ms || 0) - (b.duration_ms || 0) || a.title.localeCompare(b.title, 'ru');
        var av = String(a[col] || '').toLowerCase(), bv = String(b[col] || '').toLowerCase();
        if (col === 'title' || col === 'album') {
          return av.localeCompare(bv, 'ru', { sensitivity: 'base', numeric: true }) || String(a.artist).localeCompare(String(b.artist), 'ru');
        }
        return av.localeCompare(bv, 'ru', { sensitivity: 'base', numeric: true }) || String(a.title).localeCompare(String(b.title), 'ru');
      });
    }
    if (state.listOrder && state.listOrder.length) {
      // Порядок после «Перемешать все»: сначала треки из listOrder в сохранённом порядке,
      // затем остальные (например, новые или скрытые фильтром) — в исходном порядке.
      var pos = new Map();
      state.listOrder.forEach(function (id, i) { if (!pos.has(id)) pos.set(id, i); });
      var ordered = [], tail = [];
      list.forEach(function (t) { (pos.has(t.id) ? ordered : tail).push(t); });
      ordered.sort(function (a, b) { return pos.get(a.id) - pos.get(b.id); });
      list = ordered.concat(tail);
    }
    return list;
  }

  function clearListOrder() {
    state.listOrder = null;
  }

  // ---------- Сортировка по папкам: секции и подсекции ----------

  // Трек из секции, у которой снят зелёный флажок (не участвует в общем воспроизведении).
  function folderDisabled(t) { return !!(t && state.folderOff.size && state.folderOff.has(t.folder || '')); }

  function folderName(path) { var p = String(path || '').split('/'); return p[p.length - 1] || path; }

  // Дерево папок из уже отфильтрованного и отсортированного списка треков.
  function buildFolderTree(list) {
    var root = { path: '', name: '', depth: -1, children: [], childMap: {}, tracks: [], count: 0 };
    list.forEach(function (t) {
      var parts = String(t.folder || '').split('/').filter(function (s) { return !!s; });
      var node = root;
      for (var i = 0; i < parts.length; i++) {
        var key = parts.slice(0, i + 1).join('/');
        if (!node.childMap[key]) {
          var ch = { path: key, name: parts[i], depth: i, children: [], childMap: {}, tracks: [], count: 0 };
          node.childMap[key] = ch;
          node.children.push(ch);
        }
        node = node.childMap[key];
      }
      node.tracks.push(t);
    });
    (function count(n) {
      var c = n.tracks.length;
      for (var i = 0; i < n.children.length; i++) c += count(n.children[i]);
      n.count = c;
      return c;
    })(root);
    return root;
  }

  // Все папки библиотеки (ключ — путь относительно music_dir, как t.folder).
  function allFolderPaths() {
    var paths = [], seen = new Set();
    state.tracks.forEach(function (t) {
      var parts = String(t.folder || '').split('/').filter(function (s) { return !!s; });
      for (var i = 0; i < parts.length; i++) {
        var key = parts.slice(0, i + 1).join('/');
        if (!seen.has(key)) { seen.add(key); paths.push(key); }
      }
    });
    return paths;
  }

  // Флажок секции действует на все её подсекции и треки.
  function setFolderEnabled(path, on) {
    var prefix = path + '/';
    if (on) {
      state.folderOff.delete(path);
      Array.from(state.folderOff).forEach(function (k) { if (k.indexOf(prefix) === 0) state.folderOff.delete(k); });
    } else {
      state.folderOff.add(path);
      allFolderPaths().forEach(function (k) { if (k.indexOf(prefix) === 0) state.folderOff.add(k); });
    }
    savePrefs();
  }

  // Все треки секции (включая вложенные папки) — для «Добавить в альбом».
  function folderTracksAll(path) {
    var prefix = path + '/';
    var out = [];
    state.tracks.forEach(function (t) {
      var f = t.folder || '';
      if (f === path || f.indexOf(prefix) === 0) out.push(t.id);
    });
    return out;
  }

  function folderCheckHtml(path) {
    var on = !state.folderOff.has(path);
    return '<button class="fs-check' + (on ? ' on' : '') + '" data-fs-check="' + esc(path) + '" role="checkbox" aria-checked="' + (on ? 'true' : 'false') + '" title="' +
      (on ? 'Треки секции участвуют в воспроизведении (нажмите, чтобы снять)' : 'Треки секции не воспроизводятся в общем списке (нажмите, чтобы включить)') + '">' + ic('check') + '</button>';
  }

  function folderNodeHtml(node) {
    var collapsed = state.folderCollapsed.has(node.path);
    var html = '<div class="fs-node' + (node.depth === 0 ? ' fs-top' : '') + '" data-fs-node="' + esc(node.path) + '">' +
      '<div class="fs-head" data-fs-head="' + esc(node.path) + '" style="--fs-depth:' + node.depth + '">' +
        '<button class="fs-toggle' + (collapsed ? ' collapsed' : '') + '" data-fs-toggle="' + esc(node.path) + '" aria-expanded="' + (collapsed ? 'false' : 'true') + '" title="' + (collapsed ? 'Развернуть секцию' : 'Свернуть секцию') + '">' + ic('chevron_down') + '</button>' +
        folderCheckHtml(node.path) +
        '<span class="fs-ico svg-ico">' + ic('folder_open') + '</span>' +
        '<span class="fs-name">' + esc(node.name) + '</span>' +
        '<span class="fs-count">' + plural(node.count, 'трек', 'трека', 'треков') + '</span>' +
        '<button class="fs-more" data-fs-more="' + esc(node.path) + '" title="Действия с секцией" aria-label="Действия с секцией">' + ic('dots') + '</button>' +
      '</div>';
    if (!collapsed) {
      html += '<div class="fs-body">';
      for (var i = 0; i < node.tracks.length; i++) html += rowHtml(node.tracks[i]);
      for (var j = 0; j < node.children.length; j++) html += folderNodeHtml(node.children[j]);
      html += '</div>';
    }
    html += '</div>';
    return html;
  }

  function renderFolderSections(listHost, list) {
    var tree = buildFolderTree(list);
    var html = '';
    for (var i = 0; i < tree.tracks.length; i++) html += rowHtml(tree.tracks[i]);
    for (var j = 0; j < tree.children.length; j++) html += folderNodeHtml(tree.children[j]);
    listHost.classList.add('folder-list');
    listHost.innerHTML = html;
  }

  function rowHtml(t) {
    var cur = state.currentId === t.id;
    var artist = t.artist ? esc(t.artist) : '<span style="color:var(--text3)">Неизвестный исполнитель</span>';
    var dur = fmtTime((t.duration_ms || 0) / 1000);
    // Текущий трек: обложка с оверлеем play/pause, прогресс во всю ширину строки до счётчика времени,
    // справа — время (без наведения) или иконки действий (при наведении).
    var acts = cur
      ? '<div class="tr-acts">' +
          '<button class="tr-act" data-tact="waves" title="Волны (заглушка)" aria-label="Волны">' + ic('tr_waves') + '</button>' +
          '<button class="tr-act" data-tact="menu" data-more="' + t.id + '" title="Действия с треком" aria-label="Действия с треком">' + ic('tr_dots') + '</button>' +
        '</div>'
      : '';
    var right = cur
      ? '<div class="tr-right"><span class="tr-elapsed">' + state.curTimeStr + '</span></div>'
      : '<div class="tr-right"><span class="tr-dur">' + dur + '</span>' +
        '<button class="tr-more" data-more="' + t.id + '" title="Действия с треком" aria-label="Действия с треком">' + ic('dots') + '</button></div>';
    // Полоса прогресса текущего трека — слайдер: клик/перетаскивание переводят на нужную позицию (как в плеере).
    var rowPct = ((state.rowRatio || 0) * 100).toFixed(2) + '%';
    var progress = cur
      ? '<div class="tr-progress" role="slider" aria-label="Позиция трека" aria-valuemin="0" aria-valuemax="' + Math.round(state.rowDur || 0) +
        '" aria-valuenow="' + Math.round(state.rowSec || 0) + '" tabindex="0" style="--fill:' + rowPct + '">' +
        '<div class="tr-progress-fill" style="width:' + rowPct + '"></div></div>'
      : '';
    return '<div class="track-row' + (cur ? ' playing' : '') + ((IS_CLIENT && state.online === false && !isTrackCached(t.id)) ? ' off-nocache' : '') + '" data-id="' + t.id + '">' +
      '<div class="tr-cover" data-seed="' + esc(t.id) + '" title="' + (cur && state.playing ? 'Пауза' : 'Воспроизвести') + '">' + coverInner(t) +
      '<span class="tr-cover-ico"><span class="svg-ico ic-play">' + ic('ovl_play') + '</span><span class="svg-ico ic-pause">' + ic('ovl_pause') + '</span></span></div>' +
      '<div class="tr-main"><div class="tr-title">' + esc(t.title) + '</div><div class="tr-artist">' + artist + '</div></div>' +
      right + acts + progress + '</div>';
  }

  function renderLibrarySections() {
    if (state.view.type !== 'library' || state.tab !== 'music') return;
    renderAlbumsSection();
    var listHost = $('#trackList');
    if (!listHost) return;
    var sortLabel = $('#sortLabel');
    if (sortLabel) sortLabel.textContent = SORT_LABELS[state.sort] || SORT_LABELS['default'];
    var list = visibleTracks();
    state.visibleIds = list.map(function (t) { return t.id; });
    var titleEl = $('#tracksTitle');
    if (titleEl) titleEl.textContent = state.q.trim() ? 'Треки · найдено ' + list.length : 'Треки';

    var shuffleBtn = $('#btnShuffleAll');
    if (shuffleBtn) shuffleBtn.disabled = list.length === 0;

    // Кнопка «Выделить все папки» / «Снять выделение» (на месте бывшей «Создать альбом») — только в сортировке по папкам.
    var foldBtn = $('#btnFoldersAll');
    if (foldBtn) {
      var showFold = state.sort === 'folders';
      foldBtn.hidden = !showFold;
      if (showFold) {
        var allOn = state.folderOff.size === 0;
        foldBtn.innerHTML = (allOn ? ic('close16') : ic('check')) + '<span>' + (allOn ? 'Снять выделение' : 'Выделить все папки') + '</span>';
        foldBtn.title = allOn ? 'Снять флажки у всех папок — их треки не будут играть в общем списке' : 'Поставить зелёные флажки всем папкам — их треки снова играют в общем списке';
        foldBtn.disabled = allFolderPaths().length === 0;
      }
    }

    if (!state.tracks.length) {
      listHost.innerHTML = '<div class="empty"><div class="empty-ico">' + ic('note_music') + '</div>' +
        '<div class="empty-title">В папке пока нет музыки</div>' +
        '<div class="empty-text">Укажите папку с музыкой в приложении VK Music Local и нажмите «Обновить библиотеку».<br>' +
        (state.musicDir ? 'Текущая папка: <code>' + esc(state.musicDir) + '</code>' : '') + '</div></div>';
      return;
    }
    if (!list.length) {
      listHost.innerHTML = '<div class="empty"><div class="empty-ico">' + ic('search') + '</div>' +
        '<div class="empty-title">Ничего не найдено</div>' +
        '<div class="empty-text">По запросу «' + esc(state.q.trim()) + '» треков нет. Попробуйте изменить запрос.</div></div>';
      return;
    }
    if (state.sort === 'folders') { renderFolderSections(listHost, list); return; }
    listHost.classList.remove('folder-list');
    var html = '';
    for (var i = 0; i < list.length; i++) html += rowHtml(list[i]);
    listHost.innerHTML = html;
  }

  function renderStubView(tab) {
    var info = STUB_INFO[tab] || { title: 'Раздел', text: 'Заглушка.' };
    content.innerHTML = toolbarHtml() +
      '<section class="card section-card"><div class="empty">' +
      '<div class="empty-ico">' + ic(tab === 'radio' ? 'note_music' : 'services') + '</div>' +
      '<div class="empty-title">' + esc(info.title) + '</div>' +
      '<div class="empty-text">' + esc(info.text) + '</div>' +
      '<div style="margin-top:16px"><button class="btn-primary" data-tab="music">Перейти к музыке</button></div>' +
      '</div></section>';
  }

  // ---------- Контент: альбом ----------

  function resolvedAlbumIds(a) {
    var ids = [];
    (a.items || []).forEach(function (i) {
      if (i.track_id && state.byId.has(i.track_id)) ids.push(i.track_id);
    });
    return ids;
  }

  function renderAlbumView() {
    var a = state.albums.find(function (x) { return x.id === state.albumId; });
    if (!a) { state.view = { type: 'library' }; state.albumId = null; renderContent(); return; }
    var ids = resolvedAlbumIds(a);
    var tracks = ids.map(function (id) { return state.byId.get(id); });
    var totalSec = tracks.reduce(function (s, t) { return s + (t.duration_ms || 0) / 1000; }, 0);
    var unresolved = a.items.length - ids.length;
    var meta = tracks.length ? (plural(tracks.length, 'трек', 'трека', 'треков') + ' · ' + fmtTotal(totalSec)) : 'пока пусто';
    if (unresolved > 0) meta += ' · не найдено: ' + unresolved;
    var cover = a.has_cover
      ? '<img src="/api/albums/' + a.id + '/cover?v=' + encodeURIComponent(state.version) + '" alt="" loading="lazy">'
      : fallbackHtml(a.name, 'note_music');

    var rows = '';
    if (!a.items.length) {
      rows = '<div class="empty"><div class="empty-ico">' + ic('queue') + '</div>' +
        '<div class="empty-title">В альбоме пока нет треков</div>' +
        '<div class="empty-text">Добавьте треки из библиотеки или через меню «Добавить в альбом» на строке трека.</div>' +
        '<div style="margin-top:16px"><button class="btn-primary" data-album-add="' + a.id + '">' + ic('plus') + ' Добавить треки</button></div></div>';
    } else {
      a.items.forEach(function (item) {
        var t = item.track_id ? state.byId.get(item.track_id) : null;
        if (t) { rows += rowHtml(t); }
        else {
          rows += '<div class="track-row unresolved">' +
            '<div class="tr-cover" data-seed="' + esc(a.name) + '">' + fallbackHtml(a.name, 'help') + '</div>' +
            '<div class="tr-main"><div class="tr-title">' + esc(item.raw) + '</div><div class="tr-artist">Не найден в библиотеке</div></div>' +
            '<div class="tr-right"><span class="badge-missing">нет файла</span></div></div>';
        }
      });
    }

    content.innerHTML = '<div class="album-view">' +
      '<section class="card section-card">' +
      '<a href="#" class="album-back" data-action="album-back">' + ic('back') + 'К музыке</a>' +
      '<div class="album-info">' +
      '<div class="album-cover-lg" data-seed="' + esc(a.id) + '" data-icon="note_music">' + cover + '</div>' +
      '<div class="album-meta"><div class="album-name">' + esc(a.name) + '</div>' +
      '<div class="album-sub">' + esc(meta) + '</div>' +
      '<div class="album-file">Хранится в config.toml · блок [[albums]]</div>' +
      '<div class="album-buttons">' +
      '<button class="btn-primary" data-album-play="' + a.id + '"' + (ids.length ? '' : ' disabled') + '>' + ic('play') + 'Играть</button>' +
      '<button class="btn-secondary" data-album-shuffle="' + a.id + '"' + (ids.length ? '' : ' disabled') + '>' + ic('shuffle') + 'Перемешать</button>' +
      '<button class="btn-secondary" data-album-add="' + a.id + '" title="Выбрать треки и добавить в альбом">' + ic('plus') + 'Добавить треки</button>' +
      '<button class="btn-soft danger" data-album-delete="' + a.id + '" title="Удалить альбом">' + ic('trash') + 'Удалить</button>' +
      '</div></div></div></section>' +
      '<section class="card tracks-card"><div class="section-head"><div class="section-title">Треки альбома</div>' +
      '<span class="album-raw">' + a.items.length + ' в файле</span></div>' +
      '<div class="track-list" id="albumTrackList">' + rows + '</div></section></div>';
    state.visibleIds = ids;
    state.albumVisibleIds = ids;
  }

  function renderAlbumsIndexView() {
    var cards = '';
    state.albums.forEach(function (a) { cards += albumCardHtml(a); });
    content.innerHTML = '<div class="albums-index">' +
      '<section class="card section-card"><div class="section-head">' +
      '<a href="#" class="album-back" data-action="album-back" style="margin-bottom:0">' + ic('back') + 'К музыке</a>' +
      '<div class="section-title" style="margin-left:6px">Альбомы</div>' +
      '<button class="btn-soft" id="btnNewAlbum" style="margin-left:auto" title="Создать новый альбом">' + ic('plus') + '<span>Создать альбом</span></button>' +
      '</div>' +
      '<div class="carousel" style="flex-wrap:wrap;overflow:visible;row-gap:18px">' + (cards || '<div class="empty-text">Альбомов пока нет</div>') + '</div>' +
      '</section></div>';
  }

  // ---------- Плеер ----------

  function streamUrl(id) { return '/api/stream/' + encodeURIComponent(id); }

  function currentTrack() { return state.currentId ? state.byId.get(state.currentId) || null : null; }

  function updateNowPlaying(force) {
    var t = currentTrack();
    // Верхняя панель плеера видна только когда загружен трек.
    document.body.classList.toggle('has-player', !!t);
    var titleEl = $('#pTitle'), artistEl = $('#pArtist');
    titleEl.textContent = t ? t.title : 'Выберите трек';
    titleEl.classList.toggle('idle', !t);
    artistEl.textContent = t ? (t.artist || 'Неизвестный исполнитель') : 'Музыка из вашей папки';
    var coverEl = $('#pCover');
    if (force || coverEl.dataset.trackId !== (t ? t.id : '')) {
      coverEl.dataset.trackId = t ? t.id : '';
      coverEl.dataset.seed = t ? t.id : 'vkmusic';
      coverEl.innerHTML = t ? coverInner(t) : fallbackHtml('vkmusic', 'note_music');
    }
    document.title = t ? (t.title + ' — ' + (t.artist || 'VK Music Local')) : 'Моя музыка';
    updateMediaSession(t);
    if (state.playerExpanded) {
      if (!t) setPlayerExpanded(false);
      else if (force || state.detailsTrackId !== t.id) syncDetails(true);
    }
  }

  // ---------- Развёрнутый плеер: метаданные трека ----------

  var detailsCloseTimer = null;

  function setPlayerExpanded(on) {
    var t = currentTrack();
    if (on && !t) return;
    state.playerExpanded = !!on;
    var tp = $('#tp'), det = $('#pDetails');
    if (!tp || !det) return;
    det.classList.toggle('client-readonly', IS_CLIENT);
    if (IS_CLIENT) {
      // В Android-клиенте метаданные — выезжающая шторка под верхним плеером (сам плеер не разворачивается).
      tp.classList.remove('expanded');
      document.body.classList.remove('player-expanded');
      det.classList.remove('d-drag');
      det.style.transform = '';
      if (detailsCloseTimer) { clearTimeout(detailsCloseTimer); detailsCloseTimer = null; }
      if (state.playerExpanded) {
        det.hidden = false;
        det.scrollTop = 0;
        void det.offsetWidth; // форсируем перерисовку, чтобы сработал переход transform
        det.classList.add('d-open');
        syncDetails(true);
      } else {
        det.classList.remove('d-open');
        var errC = $('#dError');
        if (errC) errC.textContent = '';
        state.detailsTrackId = null;
        // Скрываем шторку после того, как она уехала под плеер.
        detailsCloseTimer = setTimeout(function () {
          detailsCloseTimer = null;
          if (!state.playerExpanded) det.hidden = true;
        }, 300);
      }
      return;
    }
    tp.classList.toggle('expanded', state.playerExpanded);
    document.body.classList.toggle('player-expanded', state.playerExpanded);
    det.hidden = !state.playerExpanded;
    if (state.playerExpanded) {
      syncDetails(true);
    } else {
      var err = $('#dError');
      if (err) err.textContent = '';
      state.detailsTrackId = null;
    }
  }

  function togglePlayerDetails() {
    if (!currentTrack()) return;
    setPlayerExpanded(!state.playerExpanded);
  }

  function syncDetails(force) {
    var t = currentTrack();
    if (!t || !state.playerExpanded) return;
    if (!force && state.detailsTrackId === t.id) return;
    state.detailsTrackId = t.id;
    var ti = $('#dTitle'), ar = $('#dArtist'), al = $('#dAlbum');
    if (ti) ti.value = t.title || '';
    if (ar) ar.value = t.artist || '';
    if (al) al.value = t.album || '';
    if (IS_CLIENT) {
      // В клиенте значения показываются блоками с переносом длинного текста (поля ввода скрыты).
      var tt = $('#dTitleText'), at = $('#dArtistText'), lt = $('#dAlbumText');
      if (tt) tt.textContent = t.title || '';
      if (at) at.textContent = t.artist || '';
      if (lt) lt.textContent = t.album || '';
    }
    var err = $('#dError');
    if (err) err.textContent = '';
    var info = $('#dInfo');
    if (info) {
      var fn = (t.rel_path || '').split('/').pop();
      info.textContent = (fn ? fn + ' · ' : '') + fmtTotal(Math.round((t.duration_ms || 0) / 1000));
      info.title = fn || '';
    }
  }

  function saveDetails() {
    if (IS_CLIENT) return;
    var t = currentTrack();
    if (!t || state.detailsBusy) return;
    var title = (($('#dTitle') && $('#dTitle').value) || '').trim();
    var artist = (($('#dArtist') && $('#dArtist').value) || '').trim();
    var album = (($('#dAlbum') && $('#dAlbum').value) || '').trim();
    var errEl = $('#dError');
    if (errEl) errEl.textContent = '';
    if (!title) {
      if (errEl) errEl.textContent = 'Название не может быть пустым';
      else toast('Название не может быть пустым');
      return;
    }
    state.detailsBusy = true;
    setBusy('#dSave', true, 'Сохранение…');
    updateTrackTags(t.id, { title: title, artist: artist, album: album }).then(function (res) {
      state.detailsBusy = false;
      setBusy('#dSave', false, 'Сохранить');
      applyTrackUpdate(res);
      syncDetails(true);
      toast('Метаданные сохранены');
    }).catch(function (err) {
      state.detailsBusy = false;
      setBusy('#dSave', false, 'Сохранить');
      if (errEl) errEl.textContent = err.message;
      else toast('Не удалось сохранить: ' + err.message);
    });
  }

  function updateMediaSession(t) {
    if (!('mediaSession' in navigator)) return;
    try {
      if (t) {
        var artwork = [];
        if (t.cover && t.cover.kind !== 'none') artwork.push({ src: location.origin + '/api/cover/' + t.id, sizes: '512x512' });
        navigator.mediaSession.metadata = new MediaMetadata({
          title: t.title, artist: t.artist || '', album: t.album || '', artwork: artwork
        });
      }
      navigator.mediaSession.playbackState = state.playing ? 'playing' : 'paused';
    } catch (e) { /* ignore */ }
  }

  function updateRowsPlaying() {
    // Вид строки зависит от того, играет ли трек (прогресс, иконки действий, время),
    // поэтому перерисовываем только строки, у которых сменилось состояние.
    $$('.track-row[data-id]').forEach(function (row) {
      var id = row.dataset.id;
      var cur = id === state.currentId;
      if (row.classList.contains('playing') === cur) return;
      var t = state.byId.get(id);
      if (!t) return;
      var tmp = document.createElement('div');
      tmp.innerHTML = rowHtml(t);
      var fresh = tmp.firstChild;
      if (row.classList.contains('menu-open')) fresh.classList.add('menu-open');
      row.parentNode.replaceChild(fresh, row);
    });
    syncRowIcons();
  }

  function renderTransport() {
    var t = currentTrack();
    var playBtn = $('#pPlay');
    var active = state.playing || state.loading;
    playBtn.innerHTML = ic(active ? 'tp_pause' : 'tp_play');
    playBtn.classList.toggle('loading', !!state.loading);
    playBtn.title = state.loading ? 'Загрузка…' : (state.playing ? 'Пауза (Пробел)' : 'Воспроизвести (Пробел)');
    playBtn.disabled = !t && state.tracks.length === 0 && !state.queue.length;
    document.body.classList.toggle('playing', state.playing && !!t);
    document.body.classList.toggle('paused', !state.playing);

    var sh = $('#pShuffle');
    sh.classList.toggle('on', state.shuffle);
    sh.title = state.shuffle ? 'Перемешивание включено' : 'Перемешивание';
    var rep = $('#pRepeat');
    var repIcon = state.repeat === 'one' ? 'tp_repeat_one' : 'tp_repeat';
    if (rep.dataset.icon !== repIcon) {
      rep.innerHTML = ic(repIcon);
      rep.dataset.icon = repIcon;
    }
    rep.classList.toggle('on', state.repeat !== 'off');
    rep.classList.toggle('one', state.repeat === 'one');
    rep.title = state.repeat === 'one' ? 'Повтор одного трека' : state.repeat === 'all' ? 'Повтор всех треков' : 'Повтор выключен';

    var mute = $('#pMute');
    mute.innerHTML = ic((state.muted || state.volume === 0) ? 'volume_off' : 'tp_volume');
    mute.title = state.muted ? 'Включить звук (M)' : 'Выключить звук (M)';
    setRange($('#pVolume'), state.muted ? 0 : state.volume);
    var prev = $('#pPrev'), next = $('#pNext');
    prev.disabled = !t; next.disabled = !t;
    updateRowsPlaying();
  }

  function syncRowIcons() {
    // tooltips на обложках текущего трека
    $$('.track-row.playing .tr-cover').forEach(function (c) {
      c.title = state.playing ? 'Пауза' : 'Воспроизвести';
    });
  }

  function renderProgressDom() {
    setRange($('#pVolume'), state.muted ? 0 : state.volume);
  }

  function setRange(el, ratio) {
    if (!el) return;
    ratio = Math.min(1, Math.max(0, Number(ratio) || 0));
    el.style.setProperty('--fill', (ratio * 100).toFixed(2) + '%');
    el.setAttribute('aria-valuenow', String(Math.round(ratio * 100)));
  }

  function trackDuration() {
    if (isFinite(audio.duration) && audio.duration > 0) return audio.duration;
    var t = currentTrack();
    return t ? (t.duration_ms || 0) / 1000 : 0;
  }

  function setRowProgress(ratio, timeStr, curSec, durSec) {
    ratio = Math.min(1, Math.max(0, Number(ratio) || 0));
    var pct = (ratio * 100).toFixed(2) + '%';
    state.rowRatio = ratio;
    if (curSec != null) state.rowSec = curSec;
    if (durSec != null) state.rowDur = durSec;
    $$('.tr-progress').forEach(function (el) {
      el.style.setProperty('--fill', pct);
      el.setAttribute('aria-valuenow', String(Math.round(state.rowSec)));
      el.setAttribute('aria-valuemax', String(Math.round(state.rowDur)));
    });
    $$('.tr-progress-fill').forEach(function (el) { el.style.width = pct; });
    if (timeStr != null) $$('.tr-elapsed').forEach(function (el) { el.textContent = timeStr; });
  }

  function updateProgress(cur, dur) {
    var d = dur != null ? dur : trackDuration();
    var c = cur != null ? cur : (audio.currentTime || 0);
    if (!currentTrack()) { d = 0; c = 0; }
    var ratio = d > 0 ? Math.min(1, c / d) : 0;
    if (!state.draggingSeek) {
      setRange($('#pSeek'), ratio);
      $('#pSeek').setAttribute('aria-valuemax', String(Math.round(d)));
      $('#pSeek').setAttribute('aria-valuenow', String(Math.round(c)));
      state.curTimeStr = fmtTime(c);
      setRowProgress(ratio, state.curTimeStr, c, d);
    }
    $('#pCur').textContent = fmtTime(c);
  }

  function setLoading(v) {
    if (state.loading === v) return;
    state.loading = v;
    renderTransport();
  }

  function startPlayback(queueIds, index, opts) {
    opts = opts || {};
    if (!queueIds || !queueIds.length) return;
    queueIds = queueIds.filter(function (id) { return state.byId.has(id); });
    if (!queueIds.length) return;
    if (!(index >= 0 && index < queueIds.length)) index = 0;
    state.queue = queueIds.slice();
    state.index = index;
    var t = state.byId.get(queueIds[index]);
    state.currentId = t.id;
    state.pendingSeek = opts.startPos || 0;
    var token = ++playToken;
    audio.pause();
    audio.src = streamUrl(t.id);
    state.playing = false;
    state.loading = true;
    try { audio.load(); } catch (e) { /* ignore */ }
    updateNowPlaying();
    updateProgress(opts.startPos || 0, (t.duration_ms || 0) / 1000);
    renderTransport();
    if (opts.autoplay !== false) {
      var p = audio.play();
      if (p && p.catch) {
        p.catch(function (err) {
          if (token !== playToken) return;
          if (err && err.name === 'AbortError') return;
          state.loading = false;
          renderTransport();
          toast('Не удалось воспроизвести «' + t.title + '»');
        });
      }
    } else {
      state.loading = false;
      renderTransport();
    }
    if (navigator.mediaSession && navigator.mediaSession.setPositionState && t.duration_ms) {
      try { navigator.mediaSession.setPositionState({ duration: t.duration_ms / 1000, position: Math.min(t.duration_ms / 1000, opts.startPos || 0), playbackRate: 1 }); } catch (e) { /* ignore */ }
    }
    savePrefs();
  }

  function togglePlay() {
    if (!state.currentId) {
      if (state.queue.length) { startPlayback(state.queue, Math.max(0, state.index)); return; }
      var ids = visiblePlayableIds();
      if (!ids.length) { toast('Нет треков для воспроизведения'); return; }
      playFromList(ids[0]);
      return;
    }
    if (audio.paused) {
      if (audio.ended) audio.currentTime = 0;
      var p = audio.play();
      if (p && p.catch) p.catch(function (err) { if (err && err.name !== 'AbortError') toast('Не удалось воспроизвести трек'); });
    } else {
      audio.pause();
    }
  }

  // Треки для общего воспроизведения: из списка исключаются треки секций, у которых снят зелёный флажок
  // (в открытом альбоме флажки секций не действуют).
  function visiblePlayableIds() {
    if (!state.folderOff.size || state.view.type !== 'library') return state.visibleIds.slice();
    return state.visibleIds.filter(function (id) {
      var t = state.byId.get(id);
      return t && !folderDisabled(t);
    });
  }

  function playFromList(id) {
    if (!state.byId.has(id)) return;
    if (!isTrackPlayable(id)) { offlineToast(); return; }
    var ids = visiblePlayableIds();
    if (ids.indexOf(id) < 0) {
      // Явный клик по треку из снятой секции: играем именно его, а дальше — включённые треки списка.
      var prev = [], placed = false;
      for (var pi = 0; pi < state.visibleIds.length; pi++) {
        var pid = state.visibleIds[pi];
        if (pid === id) { prev.push(id); placed = true; }
        else if (ids.indexOf(pid) >= 0) prev.push(pid);
      }
      if (!placed) prev.push(id);
      ids = prev;
    }
    state.queueOrigin = ids.slice();
    if (state.shuffle) {
      var rest = shuffleArray(ids.filter(function (x) { return x !== id; }));
      state.queue = [id].concat(rest);
      startPlayback(state.queue, 0);
    } else {
      var idx = ids.indexOf(id);
      state.queue = ids.slice();
      startPlayback(state.queue, idx);
    }
  }

  function playShuffleAll() {
    // «Перемешать все»: перемешиваем сам список треков (игнорируя сортировку, пока
    // в меню сортировки не выберут другую), а воспроизведение идёт по очереди
    // в новом порядке списка. Верхний переключатель перемешивания не трогаем.
    var ids = visiblePlayableIds();
    if (!ids.length) { toast('Нет треков для воспроизведения'); return; }
    var shuffled = shuffleArray(ids);
    var rest = state.tracks.map(function (t) { return t.id; }).filter(function (id) {
      return shuffled.indexOf(id) < 0;
    });
    state.listOrder = shuffled.concat(rest);
    renderLibrarySections();
    var order = visiblePlayableIds();
    if (!order.length) { toast('Нет треков для воспроизведения'); return; }
    state.queueOrigin = order.slice();
    state.queue = order.slice();
    startPlayback(state.queue, 0);
    savePrefs();
  }

  function playAlbum(id, shuffled) {
    var a = state.albums.find(function (x) { return x.id === id; });
    if (!a) return;
    var ids = resolvedAlbumIds(a);
    if (!ids.length) { toast('В альбоме нет найденных треков'); return; }
    state.queueOrigin = ids.slice();
    state.queue = shuffled ? shuffleArray(ids) : ids.slice();
    startPlayback(state.queue, 0);
  }

  function nextTrack(auto) {
    if (!state.queue.length) return;
    var i = state.index + 1;
    if (i >= state.queue.length) {
      if (state.repeat === 'all' || !auto) {
        if (state.repeat !== 'all' && auto) { stopAtEnd(); return; }
        if (state.repeat !== 'all' && !auto && state.index === state.queue.length - 1) { stopAtEnd(); return; }
        i = 0;
      }
    }
    startPlayback(state.queue, i);
  }

  function stopAtEnd() {
    state.playing = false;
    state.loading = false;
    try { audio.pause(); audio.currentTime = 0; } catch (e) { /* ignore */ }
    state.pendingSeek = 0;
    updateProgress(0, trackDuration());
    renderTransport();
    savePrefs();
  }

  function prevTrack() {
    if (!state.queue.length || !state.currentId) return;
    if (audio.currentTime > 3) { seekTo(0); return; }
    var i = state.index - 1;
    if (i < 0) i = state.repeat === 'all' ? state.queue.length - 1 : 0;
    startPlayback(state.queue, i);
  }

  function seekTo(sec) {
    if (!state.currentId) return;
    var d = trackDuration();
    if (!(d > 0)) return;
    sec = Math.min(d - 0.05, Math.max(0, sec));
    try { audio.currentTime = sec; } catch (e) { /* ignore */ }
    updateProgress(sec, d);
    savePrefs();
  }

  function seekBy(delta) {
    if (!state.currentId) return;
    seekTo((audio.currentTime || 0) + delta);
  }

  function setVolume(v) {
    v = Math.min(1, Math.max(0, v));
    state.volume = v;
    if (v > 0 && state.muted) state.muted = false;
    applyVolume();
    renderTransport();
    savePrefs();
  }

  function applyVolume() {
    audio.volume = state.volume;
    audio.muted = state.muted;
  }

  function toggleMute() {
    state.muted = !state.muted;
    applyVolume();
    renderTransport();
    savePrefs();
  }

  function toggleShuffle() {
    state.shuffle = !state.shuffle;
    if (state.queue.length) {
      if (state.shuffle) {
        if (!state.queueOrigin.length) state.queueOrigin = state.queue.slice();
        var cur = state.currentId;
        if (cur && state.byId.has(cur)) {
          var others = state.queue.filter(function (id) { return id !== cur && state.byId.has(id); });
          // добавляем треки из исходной очереди, выпавшие из перемешанной
          state.queueOrigin.forEach(function (id) { if (id !== cur && others.indexOf(id) < 0 && state.byId.has(id)) others.push(id); });
          state.queue = [cur].concat(shuffleArray(others));
          state.index = 0;
        } else {
          state.queue = shuffleArray(state.queue);
          state.index = -1;
        }
      } else {
        var origin = state.queueOrigin.filter(function (id) { return state.byId.has(id); });
        if (!origin.length) origin = state.queue.slice();
        var curId = state.currentId;
        state.queue = origin;
        state.index = curId ? origin.indexOf(curId) : -1;
      }
    }
    renderTransport();
    savePrefs();
  }

  function cycleRepeat() {
    state.repeat = state.repeat === 'off' ? 'all' : state.repeat === 'all' ? 'one' : 'off';
    renderTransport();
    savePrefs();
  }

  function addToQueue(id, mode) {
    if (!state.byId.has(id)) return;
    if (!state.currentId || state.index < 0) {
      if (mode === 'next') { playFromList(id); return; }
      // нет текущего трека — просто кладём в очередь
      if (!state.queueOrigin.length) state.queueOrigin = state.visibleIds.slice();
      state.queue = state.queue.filter(function (x) { return state.byId.has(x); });
      if (state.queue.indexOf(id) < 0) state.queue.push(id);
      state.index = -1;
      toast('Трек добавлен в очередь');
      return;
    }
    // убираем прежнее вхождение, чтобы не было дублей
    var q = state.queue.slice();
    var pos = q.indexOf(id);
    if (pos >= 0 && pos !== state.index) {
      q.splice(pos, 1);
      if (pos < state.index) state.index--;
    }
    if (mode === 'next') {
      q.splice(state.index + 1, 0, id);
      toast('Трек будет сыгран следующим');
    } else {
      q.push(id);
      toast('Трек добавлен в очередь');
    }
    state.queue = q;
  }

  // События audio
  audio.addEventListener('loadedmetadata', function () {
    var d = trackDuration();
    if (state.pendingSeek > 0) {
      try { audio.currentTime = Math.min(state.pendingSeek, Math.max(0, d - 0.2)); } catch (e) { /* ignore */ }
      state.pendingSeek = 0;
    }
    updateProgress(audio.currentTime || 0, d);
  });
  audio.addEventListener('durationchange', function () { updateProgress(); });
  audio.addEventListener('play', function () {
    state.playing = true;
    renderTransport();
    updateMediaSession(currentTrack());
  });
  audio.addEventListener('playing', function () {
    state.loading = false;
    state.playing = true;
    renderTransport();
    updateMediaSession(currentTrack());
  });
  audio.addEventListener('pause', function () {
    state.playing = false;
    state.loading = false;
    renderTransport();
    updateMediaSession(currentTrack());
    savePrefs();
  });
  audio.addEventListener('waiting', function () { if (state.playing) setLoading(true); });
  audio.addEventListener('canplay', function () { setLoading(false); });
  audio.addEventListener('timeupdate', function () { if (!state.draggingSeek) updateProgress(); });
  audio.addEventListener('ended', function () {
    if (state.repeat === 'one' && state.currentId) {
      try { audio.currentTime = 0; } catch (e) { /* ignore */ }
      var p = audio.play();
      if (p && p.catch) p.catch(function () {});
      return;
    }
    state.prefsPos = 0;
    nextTrack(true);
  });
  audio.addEventListener('error', function () {
    if (!state.currentId || audio.getAttribute('src') == null) return;
    var t = currentTrack();
    setLoading(false);
    state.playing = false;
    renderTransport();
    toast('Не удалось воспроизвести «' + (t ? t.title : 'трек') + '» — файл недоступен или формат не поддерживается');
  });

  // ---------- Прогресс и громкость: перетаскивание ----------

  function bindRange(el, opts) {
    if (!el) return;
    function ratioFromEvent(e) {
      var r = el.getBoundingClientRect();
      var x = (e.clientX - r.left) / Math.max(1, r.width);
      return Math.min(1, Math.max(0, x));
    }
    var active = false;
    el.addEventListener('pointerdown', function (e) {
      if (e.button !== undefined && e.button !== 0) return;
      active = true;
      try { el.setPointerCapture(e.pointerId); } catch (err) { /* ignore */ }
      el.classList.add('dragging');
      opts.start(ratioFromEvent(e));
      e.preventDefault();
    });
    el.addEventListener('pointermove', function (e) {
      if (!active) return;
      opts.move(ratioFromEvent(e));
    });
    function end(e) {
      if (!active) return;
      active = false;
      el.classList.remove('dragging');
      try { el.releasePointerCapture(e.pointerId); } catch (err) { /* ignore */ }
      if (opts.end) opts.end();
    }
    el.addEventListener('pointerup', end);
    el.addEventListener('pointercancel', end);
    el.addEventListener('keydown', function (e) {
      if (e.key === 'ArrowRight' || e.key === 'ArrowUp') { opts.step(1); e.preventDefault(); e.stopPropagation(); }
      else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') { opts.step(-1); e.preventDefault(); e.stopPropagation(); }
    });
  }

  bindRange($('#pSeek'), {
    start: function (r) {
      if (!state.currentId) return;
      state.draggingSeek = true;
      dragSeekPreview(r);
    },
    move: function (r) { if (state.draggingSeek) dragSeekPreview(r); },
    end: function () {
      if (!state.draggingSeek) return;
      state.draggingSeek = false;
      commitSeekPreview();
    },
    step: function (dir) { seekBy(dir * 5); }
  });
  var seekPreviewRatio = 0;
  function dragSeekPreview(r) {
    seekPreviewRatio = r;
    setRange($('#pSeek'), r);
    var d = trackDuration();
    var str = fmtTime(r * d);
    $('#pCur').textContent = str;
    setRowProgress(r, str, r * d, d);
  }
  function commitSeekPreview() {
    if (!state.currentId) return;
    var d = trackDuration();
    if (d > 0) seekTo(seekPreviewRatio * d);
  }

  // Полоса прогресса в строке текущего трека: клик и перетаскивание (как у верхней полосы плеера).
  // Обработчики делегированы документу: строка перерисовывается при смене текущего трека.
  var rowSeekEl = null, rowSeekRow = null, rowSeekPointer = null;
  function rowSeekRatio(el, e) {
    var r = el.getBoundingClientRect();
    return Math.min(1, Math.max(0, (e.clientX - r.left) / Math.max(1, r.width)));
  }
  document.addEventListener('pointerdown', function (e) {
    if (rowSeekEl) return;
    var el = e.target instanceof Element ? e.target.closest('.tr-progress') : null;
    if (!el) return;
    if (e.button !== undefined && e.button !== 0) return;
    if (!state.currentId || !el.closest('.track-row.playing')) return;
    rowSeekEl = el;
    rowSeekRow = el.closest('.track-row');
    rowSeekPointer = e.pointerId;
    rowSeekEl.classList.add('dragging');
    if (rowSeekRow) rowSeekRow.classList.add('seeking');
    try { el.setPointerCapture(e.pointerId); } catch (err) { /* ignore */ }
    state.draggingSeek = true;
    dragSeekPreview(rowSeekRatio(el, e));
    e.preventDefault();
    e.stopPropagation();
  });
  document.addEventListener('pointermove', function (e) {
    if (!rowSeekEl || e.pointerId !== rowSeekPointer) return;
    dragSeekPreview(rowSeekRatio(rowSeekEl, e));
    e.preventDefault();
  });
  function endRowSeek(e) {
    if (!rowSeekEl) return;
    if (e && e.pointerId !== undefined && e.pointerId !== rowSeekPointer) return;
    var el = rowSeekEl, row = rowSeekRow;
    rowSeekEl = null; rowSeekRow = null; rowSeekPointer = null;
    el.classList.remove('dragging');
    if (row) row.classList.remove('seeking');
    try { el.releasePointerCapture(e && e.pointerId); } catch (err) { /* ignore */ }
    if (state.draggingSeek) {
      state.draggingSeek = false;
      commitSeekPreview();
    }
  }
  document.addEventListener('pointerup', endRowSeek);
  document.addEventListener('pointercancel', endRowSeek);
  window.addEventListener('blur', function () { endRowSeek(); });

  bindRange($('#pVolume'), {
    start: function (r) { setVolumeDrag(r); },
    move: function (r) { setVolumeDrag(r); },
    step: function (dir) { setVolume(state.volume + dir * 0.05); }
  });
  var volDragTimer = null;
  function setVolumeDrag(r) {
    setVolume(r);
    if (volDragTimer) clearTimeout(volDragTimer);
    volDragTimer = setTimeout(function () { renderTransport(); }, 400);
  }

  // ---------- События библиотеки ----------

  function setQuery(q, refocus) {
    if (state.q === q) return;
    state.q = q;
    if (state.view.type !== 'library' || state.tab !== 'music') {
      // Поиск из другого раздела или со страницы альбома переносит в «Мою музыку».
      state.tab = 'music';
      state.view = { type: 'library' };
      state.albumId = null;
      if (location.hash) history.replaceState(null, '', location.pathname + location.search);
      renderContent();
      if (refocus) {
        var inp = $('#mSearchInput');
        if (inp) {
          inp.focus();
          try { inp.setSelectionRange(inp.value.length, inp.value.length); } catch (e) { /* ignore */ }
        }
      }
    } else {
      renderLibrarySections();
    }
    syncSearchInputs();
  }

  document.addEventListener('input', function (e) {
    var t = e.target;
    if (t.id === 'mSearchInput') {
      setQuery(t.value, true);
    } else if (t.id === 'cpSearch') {
      state.cpQuery = String(t.value || '');
      var cpClr = $('#cpClear'); if (cpClr) cpClr.hidden = !state.cpQuery;
      renderClientPanelResults();
    } else if (t.id === 'cpPos') {
      state.cpPos = String(t.value || '').replace(/[^0-9]/g, '');
    } else if (t.id === 'pkSearch') {
      if (state.picker) { state.picker.query = t.value; renderPickerList(); }
    } else if (t.id === 'pkName') {
      if (state.picker) {
        state.picker.name = t.value;
        validatePicker();
      }
    } else if (t.id === 'rnTitle') {
      if (state.rename) { state.rename.title = t.value; var re1 = $('#rnError'); if (re1) re1.textContent = ''; }
    } else if (t.id === 'rnArtist') {
      if (state.rename) state.rename.artist = t.value;
    } else if (t.id === 'dTitle' || t.id === 'dArtist' || t.id === 'dAlbum') {
      var de = $('#dError');
      if (de) de.textContent = '';
    }
  });

  document.addEventListener('keydown', function (e) {
    var tgt = e.target;
    var typing = tgt && (tgt.tagName === 'INPUT' || tgt.tagName === 'TEXTAREA' || tgt.isContentEditable);
    if (e.key === 'Escape') {
      if (state.clientPanelOpen) { closeClientPanel(); e.preventDefault(); return; }
      if (state.ctx) { closeCtx(); e.preventDefault(); return; }
      if (state.rename) { closeRename(); e.preventDefault(); return; }
      if (state.picker) { closePicker(); e.preventDefault(); return; }
      if (state.confirm) { closeConfirm(); e.preventDefault(); return; }
      if (typing && tgt.id === 'mSearchInput') { setQuery(''); e.preventDefault(); return; }
      if (state.playerExpanded && typing && tgt.closest && tgt.closest('#pDetails')) { tgt.blur(); e.preventDefault(); return; }
      if (typing) return;
      if (state.playerExpanded) { setPlayerExpanded(false); e.preventDefault(); return; }
      return;
    }
    if (typing) {
      if (e.key === 'Enter') {
        if (tgt && tgt.id === 'cpPos') { e.preventDefault(); cpGoToPos(); return; }
        if (tgt && tgt.id === 'cpSearch') { e.preventDefault(); tgt.blur(); return; }
        if (state.picker) {
          var btn = $('#pkConfirm');
          if (btn && !btn.disabled) btn.click();
        } else if (tgt && (tgt.id === 'rnTitle' || tgt.id === 'rnArtist')) {
          e.preventDefault();
          submitRename();
        } else if (tgt && tgt.closest && tgt.closest('#pDetails')) {
          e.preventDefault();
          if (!IS_CLIENT) saveDetails();
        }
      }
      return;
    }
    if ((e.ctrlKey || e.metaKey) && !e.altKey && (e.key === 'f' || e.key === 'F' || e.key === 'а' || e.key === 'А')) {
      e.preventDefault();
      var ms = $('#mSearchInput');
      if (!ms) { goLibrary('music'); ms = $('#mSearchInput'); }
      if (ms) { ms.focus(); ms.select(); }
      return;
    }
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    if (e.code === 'Space') {
      if (tgt && (tgt.tagName === 'BUTTON' || tgt.tagName === 'A' || (tgt.getAttribute && tgt.getAttribute('role') === 'slider'))) return;
      e.preventDefault();
      togglePlay();
    } else if (e.key === 'ArrowRight') { e.preventDefault(); if (e.shiftKey) nextTrack(false); else seekBy(5); }
    else if (e.key === 'ArrowLeft') { e.preventDefault(); if (e.shiftKey) prevTrack(); else seekBy(-5); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); setVolume(state.volume + 0.05); }
    else if (e.key === 'ArrowDown') { e.preventDefault(); setVolume(state.volume - 0.05); }
    else if (e.key === 'm' || e.key === 'M' || e.key === 'ь' || e.key === 'Ь') { toggleMute(); }
  });

  // Ошибки загрузки изображений → градиентная заглушка.
  document.addEventListener('error', function (e) {
    var img = e.target;
    if (!img || img.tagName !== 'IMG') return;
    var host = img.closest('[data-seed]');
    if (host) {
      host.innerHTML = fallbackHtml(host.dataset.seed, host.dataset.icon || 'note');
    }
  }, true);

  // Окно переименования закрывается только нажатием мимо окна (по затемнённому фону .overlay).
  // Нажатие внутри окна — в любом месте, не только в поле ввода, — окно не закрывает.
  document.addEventListener('pointerdown', function (e) {
    if (!state.rename) return;
    var ov = document.querySelector('#overlayRoot .overlay[data-kind="rename"]');
    if (!ov) return;
    var t = e.target;
    if (!(t instanceof Element)) return;
    if (t.closest('.dialog')) return;
    if (t === ov) { e.preventDefault(); closeRename(); }
  }, true);

  // Клики по динамическим элементам.
  document.addEventListener('click', function (e) {
    var t = e.target;
    if (!(t instanceof Element)) return;

    // Полноэкранная панель Android-клиента и кнопка настроек
    if (t.closest('#clientPanel')) { onClientPanelClick(t); return; }
    if (t.closest('#pSettings')) {
      if (window.Android && typeof Android.settings === 'function') Android.settings();
      return;
    }

    // Меню и оверлеи
    if (state.ctx && !t.closest('.ctx-menu')) closeCtx();

    // Модальные окна
    var overlay = t.closest('.overlay');
    if (overlay) {
      if (t === overlay) {
        if (state.rename) { closeRename(); return; }
        if (state.pickerBusy) return;
        if (state.picker) closePicker(); else if (state.confirm) closeConfirm();
        return;
      }
      if (t.closest('[data-rn-close]')) { closeRename(); return; }
      if (t.closest('[data-rn-cancel]')) { closeRename(); return; }
      if (t.closest('#rnConfirm')) { submitRename(); return; }
      // Окно переименования закрывается только кликом мимо окна (см. обработчик pointerdown выше).
      if (state.rename && t.closest('.dialog')) return;
      if (t.closest('[data-pk-close]')) { closePicker(); return; }
      if (t.closest('[data-pk-cancel]')) { closePicker(); return; }
      if (t.closest('#pkConfirm')) { submitPicker(); return; }
      if (t.closest('[data-cf-cancel]')) { closeConfirm(); return; }
      if (t.closest('#cfConfirm')) { runConfirm(); return; }
      var pick = t.closest('.pick-row');
      if (pick) { togglePick(pick.dataset.pid); return; }
      return;
    }

    // Контекстное меню
    var ctxItem = t.closest('.ctx-item');
    if (ctxItem) {
      e.preventDefault();
      onCtxItem(ctxItem);
      return;
    }

    // Поиск: очистка
    if (t.closest('#mSearchClear')) {
      setQuery('');
      var msi = $('#mSearchInput');
      if (msi) msi.focus();
      return;
    }

    // Вкладки
    var tab = t.closest('[data-tab]');
    if (tab) {
      var id = tab.dataset.tab;
      if (id === 'music') {
        if (state.view.type !== 'library' || state.tab !== 'music') { state.tab = 'music'; goLibrary('music'); }
      } else {
        state.tab = id;
        state.view = { type: 'library' };
        state.albumId = null;
        if (location.hash) history.replaceState(null, '', location.pathname + location.search);
        renderContent();
      }
      return;
    }

    // Действия в карточках
    var act = t.closest('[data-action]');
    if (act) {
      var a = act.dataset.action;
      if (a === 'albums-all') { e.preventDefault(); openAlbumsIndex(); return; }
      if (a === 'album-back') { e.preventDefault(); goLibrary(); return; }
      if (a === 'open-sort') { openSortMenuAt(act); return; }
      if (a === 'stub-share') { toast('«Поделиться» — заглушка'); return; }
      if (a === 'stub-download') { toast('«Скачать» — заглушка: треки уже лежат у вас на диске'); return; }
    }

    // Альбомы
    var playCard = t.closest('.pl-play');
    if (playCard) {
      var card = playCard.closest('[data-album]');
      if (card) { playAlbum(card.dataset.album, false); return; }
    }
    var albumCard = t.closest('.pl-card[data-album]');
    if (albumCard) { openAlbum(albumCard.dataset.album); return; }

    var ap = t.closest('[data-album-play]');
    if (ap) { playAlbum(ap.dataset.albumPlay, false); return; }
    var ash = t.closest('[data-album-shuffle]');
    if (ash) { playAlbum(ash.dataset.albumShuffle, true); return; }
    var aadd = t.closest('[data-album-add]');
    if (aadd) { openPicker({ mode: 'add', albumId: aadd.dataset.albumAdd, preselect: [] }); return; }
    var adel = t.closest('[data-album-delete]');
    if (adel) { askDeleteAlbum(adel.dataset.albumDelete); return; }

    // Кнопки треков
    if (t.closest('#btnNewAlbum')) { openPicker({ mode: 'new', preselect: [] }); return; }
    if (t.closest('#btnFoldersAll')) {
      // Выделить все папки (зелёные флажки у всех секций) / снять выделение (ни один трек секций не играет в общем списке).
      if (state.folderOff.size) state.folderOff.clear();
      else allFolderPaths().forEach(function (p) { state.folderOff.add(p); });
      savePrefs();
      renderLibrarySections();
      return;
    }
    var fsCheck = t.closest('[data-fs-check]');
    if (fsCheck) {
      var fcp = fsCheck.dataset.fsCheck;
      var wasOn = !state.folderOff.has(fcp);
      setFolderEnabled(fcp, !wasOn);
      if (wasOn) toast('Треки секции «' + folderName(fcp) + '» не будут играть в общем списке');
      renderLibrarySections();
      return;
    }
    var fsToggle = t.closest('[data-fs-toggle]');
    if (fsToggle) {
      var ftp = fsToggle.dataset.fsToggle;
      if (state.folderCollapsed.has(ftp)) state.folderCollapsed.delete(ftp); else state.folderCollapsed.add(ftp);
      savePrefs();
      renderLibrarySections();
      return;
    }
    var fsMore = t.closest('[data-fs-more]');
    if (fsMore) {
      e.stopPropagation();
      var fmr = fsMore.getBoundingClientRect();
      openFolderMenu(fsMore.dataset.fsMore, Math.min(fmr.left, window.innerWidth - 250), Math.min(fmr.bottom + 4, window.innerHeight - 260), fsMore.closest('.fs-head'));
      return;
    }
    var fsHead = t.closest('.fs-head');
    if (fsHead) {
      // Клик по шапке секции сворачивает/разворачивает её.
      var hpath = fsHead.dataset.fsHead;
      if (state.folderCollapsed.has(hpath)) state.folderCollapsed.delete(hpath); else state.folderCollapsed.add(hpath);
      savePrefs();
      renderLibrarySections();
      return;
    }
    if (t.closest('#btnShuffleAll')) { playShuffleAll(); return; }
    if (t.closest('#sortBtn')) { openSortMenuAt(t.closest('#sortBtn')); return; }
    if (t.closest('#retryLoad')) { state.loadError = null; state.loadingLib = true; renderContent(); loadLibrary(); return; }

    // Кнопки действий в строке текущего трека
    var tact = t.closest('.tr-act');
    if (tact) {
      var kind = tact.dataset.tact;
      if (kind === 'waves') { toast('«Волны» — заглушка'); return; }
      if (kind === 'menu') {
        e.stopPropagation();
        var mr = tact.getBoundingClientRect();
        openTrackMenu(tact.dataset.more, Math.min(mr.left, window.innerWidth - 250), Math.min(mr.bottom + 4, window.innerHeight - 320));
        return;
      }
    }

    var more = t.closest('.tr-more');
    if (more) {
      e.stopPropagation();
      var r = more.getBoundingClientRect();
      openTrackMenu(more.dataset.more, Math.min(r.left, window.innerWidth - 250), Math.min(r.bottom + 4, window.innerHeight - 320));
      return;
    }
    var trCover = t.closest('.tr-cover');
    if (trCover) {
      var row = trCover.closest('.track-row[data-id]');
      if (row) {
        if (row.dataset.id === state.currentId) togglePlay(); else playFromList(row.dataset.id);
      }
      return;
    }
    var trRow = t.closest('.track-row[data-id]');
    if (trRow && !t.closest('.tr-more')) {
      // клик по строке не запускает воспроизведение (как в VK — только двойной клик/обложка/меню)
    }

    // Верхняя панель плеера
    // Плеер: кнопки развёрнутой панели и разворачивание по клику на свободном месте
    if (t.closest('#tp')) {
      if (t.closest('#dSave')) { saveDetails(); return; }
      if (t.closest('#dReveal')) { var rvt = currentTrack(); if (rvt) revealTrack(rvt.id); return; }
      if (!t.closest('button, a, input, label, [role="slider"], #pCover, .tp-details')) {
        togglePlayerDetails();
        return;
      }
    }
    if (t.closest('#pPlay')) { togglePlay(); return; }
    if (t.closest('#pNext')) { nextTrack(false); return; }
    if (t.closest('#pPrev')) { prevTrack(); return; }
    if (t.closest('#pShuffle')) { toggleShuffle(); return; }
    if (t.closest('#pRepeat')) { cycleRepeat(); return; }
    if (t.closest('#pMute')) { toggleMute(); return; }
    if (t.closest('#pCover')) { togglePlay(); return; }
    if (t.closest('#tpLike')) { toast('«Нравится» — заглушка'); return; }
    if (t.closest('#tpDislike')) { toast('«Не нравится» — заглушка'); return; }
    if (t.closest('#tpWaves')) { toast('«Волны» — заглушка'); return; }
    if (t.closest('#tpLyrics')) { toast('Текст песни — заглушка'); return; }
    if (t.closest('#tpCast')) { toast('Трансляция на устройство — заглушка'); return; }
    if (t.closest('#tpShare')) { toast('«Поделиться» — заглушка'); return; }
  });

  document.addEventListener('dblclick', function (e) {
    var t = e.target;
    if (!(t instanceof Element)) return;
    if (t.closest('.ctx-menu') || t.closest('.overlay')) return;
    var row = t.closest('.track-row[data-id]');
    if (row) { playFromList(row.dataset.id); }
  });

  document.addEventListener('contextmenu', function (e) {
    var t = e.target;
    if (!(t instanceof Element)) return;
    if (t.closest('.overlay')) return;
    var row = t.closest('.track-row[data-id]');
    if (row) {
      e.preventDefault();
      openTrackMenu(row.dataset.id, e.clientX, e.clientY);
      return;
    }
    var fhead = t.closest('.fs-head');
    if (fhead) {
      e.preventDefault();
      openFolderMenu(fhead.dataset.fsHead, e.clientX, e.clientY, fhead);
      return;
    }
    if (state.ctx) closeCtx();
  });

  // ---------- Сортировка ----------

  function menuItemHtml(opts) {
    var cls = 'ctx-item' + (opts.danger ? ' danger' : '') + (opts.checked ? ' checked' : '') + (opts.sub ? ' has-sub' : '') + (opts.open ? ' open' : '');
    return '<button class="' + cls + '" data-mi="' + esc(opts.id) + '"' + (opts.sub != null ? ' data-sub="1"' : '') + (opts.data ? ' ' + opts.data : '') + '>' +
      (opts.check ? '<span class="ctx-check"></span>' : (opts.icon ? ic(opts.icon) : '')) +
      '<span class="ctx-label">' + esc(opts.label) + '</span>' +
      (opts.sub != null ? '<span class="svg-ico ctx-arrow">' + ic('chevron_down') + '</span>' : '') +
      (opts.hint ? '<span class="ctx-hint">' + esc(opts.hint) + '</span>' : '') + '</button>';
  }

  function placeMenu(el, x, y) {
    el.style.left = '0px'; el.style.top = '0px';
    var w = el.offsetWidth, h = el.offsetHeight;
    var left = Math.max(6, Math.min(x, window.innerWidth - w - 6));
    var top = Math.max(6, Math.min(y, window.innerHeight - h - 6));
    el.style.left = left + 'px'; el.style.top = top + 'px';
    return { left: left, top: top, w: w, h: h };
  }

  function closeCtx() {
    if (!state.ctx) return;
    var cur = $('.track-row.menu-open');
    if (cur) cur.classList.remove('menu-open');
    var fh = $('.fs-head.menu-open');
    if (fh) fh.classList.remove('menu-open');
    state.ctx = null;
    var root = $('#ctxRoot');
    root.innerHTML = '';
  }

  function openTrackMenu(id, x, y) {
    var t = state.byId.get(id);
    if (!t) return;
    if (!isTrackPlayable(id)) { offlineToast(); return; }
    closeCtx();
    var root = $('#ctxRoot');
    var inAlbumView = state.view.type === 'album' && !!state.albumId;
    root.innerHTML = '<div class="ctx-menu" id="ctxMain">' +
      menuItemHtml({ id: 'play', icon: 'play20', label: 'Играть' }) +
      menuItemHtml({ id: 'next', icon: 'next', label: 'Играть следующими' }) +
      menuItemHtml({ id: 'queue', icon: 'queue', label: 'Добавить в очередь' }) +
      '<div class="ctx-sep"></div>' +
      menuItemHtml({ id: 'album', icon: 'album_add', label: 'Добавить в альбом', sub: true }) +
      (inAlbumView ? menuItemHtml({ id: 'removealbum', icon: 'trash', label: 'Удалить из альбома', danger: true }) : '') +
      (IS_CLIENT ? '' : menuItemHtml({ id: 'rename', icon: 'edit', label: 'Переименовать' })) +
      (IS_CLIENT ? '' : menuItemHtml({ id: 'reveal', icon: 'folder_open', label: 'Открыть файл в проводнике' })) +
      '</div>';
    var el = $('#ctxMain');
    el.dataset.trackId = id;
    placeMenu(el, x, y);
    state.ctx = { type: 'track', trackId: id, x: x, y: y };
    var row = document.querySelector('.track-row[data-id="' + id + '"]');
    if (row) row.classList.add('menu-open');
    bindSubHover();
  }

  // Контекстное меню секции (папки): правый клик по шапке секции или кнопка «…».
  function openFolderMenu(path, x, y, headEl) {
    if (!path) return;
    closeCtx();
    var root = $('#ctxRoot');
    root.innerHTML = '<div class="ctx-menu" id="ctxMain">' +
      menuItemHtml({ id: 'album', icon: 'album_add', label: 'Добавить в альбом', sub: true }) +
      '</div>';
    var el = $('#ctxMain');
    placeMenu(el, x, y);
    state.ctx = { type: 'folder', folder: path, x: x, y: y };
    if (headEl) headEl.classList.add('menu-open');
    bindSubHover();
  }

  function openSortMenuAt(anchor) {
    closeCtx();
    var r = anchor.getBoundingClientRect();
    var root = $('#ctxRoot');
    var html = '<div class="ctx-menu" id="ctxMain">';
    Object.keys(SORT_LABELS).forEach(function (k) {
      html += menuItemHtml({ id: 'sort:' + k, label: 'по ' + SORT_LABELS[k].replace(/^по /, ''), check: true, checked: state.sort === k });
    });
    html += '</div>';
    root.innerHTML = html;
    var el = $('#ctxMain');
    placeMenu(el, Math.max(6, r.right - el.offsetWidth), r.bottom + 4);
    state.ctx = { type: 'sort' };
  }

  function bindSubHover() {
    var main = $('#ctxMain');
    if (!main) return;
    main.addEventListener('mouseover', function (e) {
      var it = e.target instanceof Element ? e.target.closest('.ctx-item') : null;
      if (it && it.dataset.mi === 'album') showAlbumSub(); else hideSub();
    });
    main.addEventListener('mouseleave', function (e) {
      // если курсор ушёл на подменю — не закрываем
      if (e.relatedTarget instanceof Element && e.relatedTarget.closest('#ctxSub')) return;
      hideSub();
    });
  }

  function showAlbumSub() {
    var main = $('#ctxMain');
    if (!main || $('#ctxSub')) return;
    var item = main.querySelector('[data-mi="album"]');
    if (!item) return;
    var sub = document.createElement('div');
    sub.className = 'ctx-menu ctx-sub';
    sub.id = 'ctxSub';
    var html = '';
    var max = Math.min(state.albums.length, 40);
    for (var i = 0; i < max; i++) {
      var a = state.albums[i];
      html += menuItemHtml({ id: 'addto:' + a.id, icon: a.has_cover ? 'image' : 'album', label: a.name });
    }
    if (state.albums.length > max) html += '<div class="ctx-empty">…и ещё ' + (state.albums.length - max) + ' (все — в окне «Добавить треки»)</div>';
    if (state.albums.length) html += '<div class="ctx-sep"></div>';
    html += menuItemHtml({ id: 'newalbum', icon: 'plus', label: 'Новый альбом…' });
    sub.innerHTML = html;
    $('#ctxRoot').appendChild(sub);
    var ir = item.getBoundingClientRect();
    sub.style.left = '0px'; sub.style.top = '0px';
    var sw = sub.offsetWidth, sh = sub.offsetHeight;
    var left = ir.right + 4;
    if (left + sw > window.innerWidth - 6) left = Math.max(6, ir.left - sw - 4);
    var top = Math.max(6, Math.min(ir.top - 6, window.innerHeight - sh - 6));
    sub.style.left = left + 'px'; sub.style.top = top + 'px';
    item.classList.add('open');
    sub.addEventListener('mouseleave', function (e) {
      if (e.relatedTarget instanceof Element && e.relatedTarget.closest('#ctxMain')) {
        var over = e.relatedTarget.closest('.ctx-item');
        if (over && over.dataset.mi === 'album') return;
      }
      hideSub();
    });
  }

  function hideSub() {
    var sub = $('#ctxSub');
    if (sub) sub.remove();
    var item = $('#ctxMain [data-mi="album"]');
    if (item) item.classList.remove('open');
  }

  function onCtxItem(item) {
    var mi = item.dataset.mi || '';
    if (mi === 'album') {
      var sub = $('#ctxSub');
      if (sub) hideSub(); else showAlbumSub();
      return;
    }
    if (mi.indexOf('sort:') === 0) {
      state.sort = mi.slice(5);
      // Любая применённая сортировка сбрасывает перемешанный порядок списка.
      clearListOrder();
      closeCtx();
      savePrefs();
      renderLibrarySections();
      return;
    }
    if (mi.indexOf('addto:') === 0) {
      var albumId = mi.slice(6);
      var ctxA = state.ctx;
      closeCtx();
      if (ctxA && ctxA.type === 'folder') addTracksToAlbum(albumId, folderTracksAll(ctxA.folder));
      else if (ctxA && ctxA.trackId) addTrackToAlbum(albumId, ctxA.trackId);
      return;
    }
    if (mi === 'newalbum') {
      var ctxN = state.ctx;
      closeCtx();
      if (ctxN && ctxN.type === 'folder') openPicker({ mode: 'new', preselect: folderTracksAll(ctxN.folder) });
      else openPicker({ mode: 'new', preselect: ctxN && ctxN.trackId ? [ctxN.trackId] : [] });
      return;
    }
    if (mi === 'removealbum') {
      var rtid = state.ctx ? state.ctx.trackId : null;
      var raid = state.albumId;
      closeCtx();
      if (rtid && raid) removeTrackFromAlbum(raid, rtid);
      return;
    }
    var id = state.ctx ? state.ctx.trackId : null;
    closeCtx();
    if (!id) return;
    if (mi === 'play') { playFromList(id); }
    else if (mi === 'next') { addToQueue(id, 'next'); }
    else if (mi === 'queue') { addToQueue(id, 'queue'); }
    else if (mi === 'rename') { openRename(id); }
    else if (mi === 'reveal') { revealTrack(id); }
  }

  // ---------- Теги трека: переименование, проводник, развёрнутый плеер ----------

  function setBusy(sel, busy, text) {
    var el = $(sel);
    if (!el) return;
    el.disabled = !!busy;
    if (text != null) el.textContent = text;
  }

  function updateTrackTags(id, payload) {
    return api('/api/tracks/' + encodeURIComponent(id) + '/tags', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(payload)
    });
  }

  function applyTrackUpdate(res) {
    if (res && res.library) {
      applyLibrary(res.library);
      renderAll();
    } else {
      loadLibrary({ silent: true });
    }
  }

  function revealTrack(id) {
    return api('/api/tracks/' + encodeURIComponent(id) + '/reveal', { method: 'POST' }).then(function () {
      toast('Файл показан в проводнике');
    }).catch(function (err) {
      toast('Не удалось открыть проводник: ' + err.message);
    });
  }

  function openRename(id) {
    if (IS_CLIENT) return;
    var t = state.byId.get(id);
    if (!t) { toast('Трек не найден'); return; }
    closeCtx();
    state.rename = { id: id, title: t.title || '', artist: t.artist || '', busy: false };
    renderRename();
    var inp = $('#rnTitle');
    if (inp) setTimeout(function () { inp.focus(); inp.select(); }, 30);
  }

  function closeRename() {
    var el = $('#overlayRoot .overlay[data-kind="rename"]');
    if (el) el.remove();
    state.rename = null;
  }

  function renderRename() {
    var old = $('#overlayRoot .overlay[data-kind="rename"]');
    if (old) old.remove();
    var r = state.rename;
    if (!r) return;
    var wrap = document.createElement('div');
    wrap.className = 'overlay';
    wrap.dataset.kind = 'rename';
    wrap.innerHTML = '<div class="dialog sm" role="dialog" aria-modal="true" aria-label="Переименовать трек">' +
      '<div class="dialog-head"><div class="dialog-title">Переименовать трек</div>' +
      '<button class="dialog-close svg-ico" data-rn-close="1" title="Закрыть">' + ic('close') + '</button></div>' +
      '<div class="dialog-body"><div class="rn-fields">' +
      '<div class="rn-field"><div class="field-label">Название</div>' +
      '<input class="text-field" id="rnTitle" type="text" maxlength="200" placeholder="Название трека" autocomplete="off" value="' + esc(r.title) + '"></div>' +
      '<div class="rn-field"><div class="field-label">Исполнитель</div>' +
      '<input class="text-field" id="rnArtist" type="text" maxlength="200" placeholder="Исполнитель" autocomplete="off" value="' + esc(r.artist) + '"></div>' +
      '<div class="field-error" id="rnError"></div>' +
      '</div></div>' +
      '<div class="dialog-foot"><span class="spacer"></span>' +
      '<button class="btn-secondary" data-rn-cancel="1">Отмена</button>' +
      '<button class="btn-primary" id="rnConfirm">Сохранить</button></div></div>';
    $('#overlayRoot').appendChild(wrap);
  }

  function submitRename() {
    var r = state.rename;
    if (!r || r.busy) return;
    var ti = $('#rnTitle'), ar = $('#rnArtist'), errEl = $('#rnError');
    var title = ((ti && ti.value) || '').trim();
    var artist = ((ar && ar.value) || '').trim();
    if (errEl) errEl.textContent = '';
    if (!title) {
      if (errEl) errEl.textContent = 'Название не может быть пустым';
      if (ti) ti.focus();
      return;
    }
    r.busy = true;
    setBusy('#rnConfirm', true, 'Сохранение…');
    updateTrackTags(r.id, { title: title, artist: artist }).then(function (res) {
      closeRename();
      applyTrackUpdate(res);
      toast('Трек переименован');
    }).catch(function (err) {
      r.busy = false;
      setBusy('#rnConfirm', false, 'Сохранить');
      if (errEl) errEl.textContent = err.message;
      else toast('Не удалось сохранить: ' + err.message);
    });
  }

  // ---------- Альбомы: API-действия ----------

  // Добавить в альбом все треки секции (папки и вложенных папок).
  function addTracksToAlbum(albumId, ids) {
    var a = state.albums.find(function (x) { return x.id === albumId; });
    if (!a) { toast('Альбом не найден'); return; }
    ids = (ids || []).filter(function (id) { return state.byId.has(id); });
    if (!ids.length) { toast('В секции нет треков'); return; }
    api('/api/albums/' + albumId + '/tracks', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ track_ids: ids })
    }).then(function (res) {
      var added = res.added || 0;
      if (added > 0) toast('Добавлено треков в альбом «' + a.name + '»: ' + added + (added < ids.length ? ' (остальные уже были)' : ''));
      else toast('Все треки секции уже есть в альбоме «' + a.name + '»');
      return loadLibrary({ silent: true });
    }).catch(function (err) { toast('Не удалось добавить треки: ' + err.message); });
  }

  function addTrackToAlbum(albumId, trackId) {
    var a = state.albums.find(function (x) { return x.id === albumId; });
    if (!a) { toast('Альбом не найден'); return; }
    api('/api/albums/' + albumId + '/tracks', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ track_ids: [trackId] })
    }).then(function (res) {
      if (res.added > 0) toast('Трек добавлен в альбом «' + a.name + '»');
      else toast('Этот трек уже есть в альбоме «' + a.name + '»');
      return loadLibrary({ silent: true });
    }).catch(function (err) { toast('Не удалось добавить трек: ' + err.message); });
  }

  function removeTrackFromAlbum(albumId, trackId) {
    var a = state.albums.find(function (x) { return x.id === albumId; });
    api('/api/albums/' + albumId + '/tracks/remove', {
      method: 'POST', headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ track_ids: [trackId] })
    }).then(function (res) {
      if (res.removed > 0) toast('Трек убран из альбома' + (a ? ' «' + a.name + '»' : ''));
      else toast('Этого трека уже нет в альбоме');
      return loadLibrary({ silent: true });
    }).catch(function (err) { toast('Не удалось убрать трек из альбома: ' + err.message); });
  }

  function askDeleteAlbum(id) {
    var a = state.albums.find(function (x) { return x.id === id; });
    if (!a) return;
    state.confirm = {
      title: 'Удалить альбом?',
      text: 'Альбом «' + a.name + '» будет удалён из config.toml (блок [[albums]]). Музыкальные файлы останутся на месте.',
      label: 'Удалить',
      action: function () {
        return api('/api/albums/' + id, { method: 'DELETE' }).then(function () {
          closeConfirm();
          toast('Альбом «' + a.name + '» удалён');
          if (state.view.type === 'album') { state.view = { type: 'library' }; state.albumId = null; }
          return loadLibrary({ silent: true });
        }).catch(function (err) { toast('Не удалось удалить альбом: ' + err.message); });
      }
    };
    renderConfirm();
  }

  function closeConfirm() {
    state.confirm = null;
    var el = $('#overlayRoot .overlay[data-kind="confirm"]');
    if (el) el.remove();
  }

  function renderConfirm() {
    closeConfirmEl();
    if (!state.confirm) return;
    var c = state.confirm;
    var wrap = document.createElement('div');
    wrap.className = 'overlay';
    wrap.dataset.kind = 'confirm';
    wrap.innerHTML = '<div class="dialog sm" role="dialog" aria-modal="true">' +
      '<div class="dialog-head"><div class="dialog-title">' + esc(c.title) + '</div>' +
      '<button class="dialog-close svg-ico" data-cf-cancel="1" title="Закрыть">' + ic('close') + '</button></div>' +
      '<div class="dialog-body"><div class="dialog-text">' + esc(c.text) + '</div></div>' +
      '<div class="dialog-foot"><span class="spacer"></span>' +
      '<button class="btn-secondary" data-cf-cancel="1">Отмена</button>' +
      '<button class="btn-primary btn-danger" id="cfConfirm">' + esc(c.label) + '</button></div></div>';
    $('#overlayRoot').appendChild(wrap);
  }
  function closeConfirmEl() {
    var el = $('#overlayRoot .overlay[data-kind="confirm"]');
    if (el) el.remove();
  }
  function runConfirm() {
    if (!state.confirm || state.confirmBusy) return;
    var btn = $('#cfConfirm');
    state.confirmBusy = true;
    if (btn) { btn.disabled = true; btn.textContent = 'Удаление…'; }
    var action = state.confirm.action;
    Promise.resolve().then(action).catch(function () {}).then(function () {
      state.confirmBusy = false;
    });
  }

  // ---------- Модальное окно выбора треков ----------

  function openPicker(opts) {
    if (!state.tracks.length) { toast('В библиотеке нет треков'); return; }
    closeCtx();
    var album = opts.mode === 'add' ? state.albums.find(function (a) { return a.id === opts.albumId; }) : null;
    if (opts.mode === 'add' && !album) { toast('Альбом не найден'); return; }
    var inAlbum = new Set();
    if (album) album.items.forEach(function (i) { if (i.track_id) inAlbum.add(i.track_id); });
    var pre = (opts.preselect || []).filter(function (id) { return state.byId.has(id) && !inAlbum.has(id); });
    state.picker = {
      mode: opts.mode, albumId: album ? album.id : null, albumName: album ? album.name : '',
      query: '', name: '', selected: new Set(pre), inAlbum: inAlbum, busy: false, error: ''
    };
    renderPicker();
    var nameInput = $('#pkName');
    if (nameInput) setTimeout(function () { nameInput.focus(); }, 30);
  }

  function closePicker() {
    var el = $('#overlayRoot .overlay[data-kind="picker"]');
    if (el) el.remove();
    state.picker = null;
  }

  function renderPicker() {
    closePickerEl();
    var p = state.picker;
    if (!p) return;
    var title = p.mode === 'new' ? 'Новый альбом' : 'Добавить в альбом';
    var wrap = document.createElement('div');
    wrap.className = 'overlay';
    wrap.dataset.kind = 'picker';
    wrap.innerHTML = '<div class="dialog" role="dialog" aria-modal="true" aria-label="' + esc(title) + '">' +
      '<div class="dialog-head"><div class="dialog-title">' + esc(title) + (p.mode === 'add' ? ' «' + esc(p.albumName) + '»' : '') + '</div>' +
      '<button class="dialog-close svg-ico" data-pk-close="1" title="Закрыть">' + ic('close') + '</button></div>' +
      '<div class="dialog-body">' +
      (p.mode === 'new'
        ? '<div class="field-label">Название альбома</div>' +
          '<input class="text-field" id="pkName" type="text" maxlength="80" placeholder="Например, Любимое" autocomplete="off" value="' + esc(p.name) + '">' +
          '<div class="field-error" id="pkError"></div>'
        : '<div class="dialog-text" style="color:var(--text2);font-size:13.5px">Отметьте треки, которые нужно добавить. Уже добавленные в альбом отмечены серым.</div>') +
      '<div class="picker-search"><span class="svg-ico">' + ic('search') + '</span>' +
      '<input class="text-field" id="pkSearch" type="text" placeholder="Поиск по трекам" autocomplete="off" value="' + esc(p.query) + '"></div>' +
      '<div class="picker-list" id="pickerList"></div>' +
      '</div>' +
      '<div class="dialog-foot"><span class="picked-count" id="pkCount"></span><span class="spacer"></span>' +
      '<button class="btn-secondary" data-pk-cancel="1">Отмена</button>' +
      '<button class="btn-primary" id="pkConfirm"></button></div></div>';
    $('#overlayRoot').appendChild(wrap);
    renderPickerList();
    validatePicker();
  }
  function closePickerEl() {
    var el = $('#overlayRoot .overlay[data-kind="picker"]');
    if (el) el.remove();
  }

  function pickerFiltered() {
    var p = state.picker;
    var q = p.query.trim().toLowerCase();
    if (!q) return state.tracks;
    var parts = q.split(/\s+/);
    return state.tracks.filter(function (t) {
      var hay = (t.title + ' ' + t.artist + ' ' + t.album + ' ' + t.folder).toLowerCase();
      for (var i = 0; i < parts.length; i++) if (hay.indexOf(parts[i]) < 0) return false;
      return true;
    });
  }

  function renderPickerList() {
    var p = state.picker;
    var host = $('#pickerList');
    if (!p || !host) return;
    var list = pickerFiltered();
    if (!list.length) {
      host.innerHTML = '<div class="picker-empty">Ничего не найдено по запросу «' + esc(p.query.trim()) + '»</div>';
      return;
    }
    var html = '';
    for (var i = 0; i < list.length; i++) {
      var t = list[i];
      var inAlb = p.inAlbum.has(t.id);
      var sel = p.selected.has(t.id) || inAlb;
      html += '<div class="pick-row' + (sel ? ' checked' : '') + (inAlb ? ' in-album' : '') + '" data-pid="' + t.id + '">' +
        '<span class="pick-check">' + ic('check') + '</span>' +
        '<div class="pick-cover" data-seed="' + esc(t.id) + '">' + coverInner(t) + '</div>' +
        '<div class="pick-main"><div class="pick-title">' + esc(t.title) + '</div><div class="pick-artist">' + esc(t.artist || 'Неизвестный исполнитель') + '</div></div>' +
        (inAlb ? '<span class="pick-in-album">уже в альбоме</span>' : '') +
        '<span class="pick-dur">' + fmtTime((t.duration_ms || 0) / 1000) + '</span></div>';
    }
    host.innerHTML = html;
  }

  function togglePick(id) {
    var p = state.picker;
    if (!p || p.busy || p.inAlbum.has(id) || !state.byId.has(id)) return;
    if (p.selected.has(id)) p.selected.delete(id); else p.selected.add(id);
    validatePicker();
    // обновляем только нужную строку
    var rows = $$('.pick-row', $('#pickerList'));
    rows.forEach(function (row) { if (row.dataset.pid === id) row.classList.toggle('checked', p.selected.has(id)); });
  }

  function selectedInLibraryOrder() {
    var p = state.picker;
    return state.tracks.filter(function (t) { return p.selected.has(t.id); }).map(function (t) { return t.id; });
  }

  function validatePicker() {
    var p = state.picker;
    if (!p) return;
    var count = p.selected.size;
    var countEl = $('#pkCount');
    if (countEl) countEl.textContent = 'Выбрано: ' + count;
    var btn = $('#pkConfirm');
    var errEl = $('#pkError');
    var name = p.name.trim();
    var err = '';
    if (p.mode === 'new') {
      if (name) {
        var low = name.toLowerCase();
        if (state.albums.some(function (a) { return a.name.toLowerCase() === low; })) err = 'Альбом с таким названием уже существует';
        else if (/[<>:"\/\\|?*]/.test(name) && !name.replace(/[<>:"\/\\|?*]/g, '').trim()) err = 'Название состоит из недопустимых символов';
      }
    }
    if (errEl) errEl.textContent = err;
    if (btn) {
      if (p.mode === 'new') {
        btn.textContent = 'Создать альбом' + (count ? ' (' + count + ')' : '');
        btn.disabled = p.busy || !name || count === 0 || !!err;
      } else {
        btn.textContent = 'Добавить' + (count ? ' (' + count + ')' : '');
        btn.disabled = p.busy || count === 0;
      }
    }
  }

  function submitPicker() {
    var p = state.picker;
    if (!p || p.busy) return;
    validatePicker();
    var btn = $('#pkConfirm');
    if (btn && btn.disabled) return;
    var ids = selectedInLibraryOrder();
    var req;
    p.busy = true;
    if (btn) { btn.disabled = true; btn.textContent = p.mode === 'new' ? 'Создание…' : 'Добавление…'; }
    if (p.mode === 'new') {
      req = api('/api/albums', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ name: p.name.trim(), track_ids: ids })
      }).then(function (res) {
        var name = p.name.trim();
        closePicker();
        toast('Альбом «' + name + '» создан · треков: ' + ids.length);
        return loadLibrary({ silent: true }).then(function () { if (res && res.id) { /* остаёмся в библиотеке */ } });
      });
    } else {
      req = api('/api/albums/' + p.albumId + '/tracks', {
        method: 'POST', headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ track_ids: ids })
      }).then(function (res) {
        var name = p.albumName;
        closePicker();
        toast(res.added > 0 ? 'В альбом «' + name + '» добавлено треков: ' + res.added : 'Выбранные треки уже были в альбоме');
        return loadLibrary({ silent: true });
      });
    }
    req.catch(function (err) {
      if (!state.picker) { toast('Ошибка: ' + err.message); return; }
      state.picker.busy = false;
      var errEl = $('#pkError');
      if (errEl) errEl.textContent = err.message;
      else toast(err.message);
      validatePicker();
    });
  }

  // ---------- Тосты ----------

  var toastTimer = null;
  function toast(text) {
    var root = $('#toastRoot');
    root.innerHTML = '<div class="toast">' + esc(text) + '</div>';
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(function () { root.innerHTML = ''; }, 3200);
  }

  // ---------- Горячие клавиши Media Session ----------

  function setupMediaSession() {
    if (!('mediaSession' in navigator)) return;
    var ms = navigator.mediaSession;
    function bind(name, fn) { try { ms.setActionHandler(name, fn); } catch (e) { /* ignore */ } }
    bind('play', function () { if (!state.playing) togglePlay(); });
    bind('pause', function () { if (state.playing) togglePlay(); });
    bind('previoustrack', function () { prevTrack(); });
    bind('nexttrack', function () { nextTrack(false); });
    bind('seekto', function (d) { if (d && typeof d.seekTime === 'number') seekTo(d.seekTime); });
    bind('seekbackward', function (d) { seekBy(-((d && d.seekOffset) || 10)); });
    bind('seekforward', function (d) { seekBy((d && d.seekOffset) || 10); });
  }

  // ---------- Android-клиент: кнопка настроек, полноэкранная панель (свайп от правого края) ----------

  function cpCurrentListIds() {
    if (state.view.type === 'album' && state.albumId) {
      var a = state.albums.find(function (x) { return x.id === state.albumId; });
      return a ? resolvedAlbumIds(a) : [];
    }
    if (state.view.type === 'library' && state.tab === 'music') {
      return visibleTracks().map(function (t) { return t.id; });
    }
    return [];
  }

  function cpFiltered() {
    var q = state.cpQuery.trim().toLowerCase();
    if (!q) return [];
    var parts = q.split(/\s+/);
    return state.tracks.filter(function (t) {
      // Ищем и по названию, и по исполнителю: каждое слово запроса должно найтись в одном из полей.
      var hay = (String(t.title || '') + ' ' + String(t.artist || '')).toLowerCase();
      for (var i = 0; i < parts.length; i++) if (hay.indexOf(parts[i]) < 0) return false;
      return true;
    });
  }

  function renderClientPanelResults() {
    var box = $('#cpResults');
    if (!box) return;
    var q = state.cpQuery.trim();
    if (!q) {
      box.innerHTML = '<div class="cp-empty">Введите часть названия трека или имя исполнителя — ниже появятся подходящие треки.</div>';
      return;
    }
    var list = cpFiltered();
    if (!list.length) {
      box.innerHTML = '<div class="cp-empty">По запросу «' + esc(q) + '» ничего не найдено.</div>';
      return;
    }
    var html = '<div class="cp-res-count">Найдено: ' + list.length + '</div><div class="track-list">';
    var max = Math.min(list.length, 100);
    for (var i = 0; i < max; i++) html += rowHtml(list[i]);
    html += '</div>';
    if (list.length > max) html += '<div class="cp-empty">Показаны первые ' + max + ' — уточните запрос.</div>';
    box.innerHTML = html;
  }

  function renderClientPanelPos() {
    var n = cpCurrentListIds().length;
    var hint = $('#cpPosHint'), inp = $('#cpPos'), btn = $('#cpGo');
    if (hint) {
      hint.textContent = n
        ? 'Треков в текущем списке: ' + n + '. Укажите номер от 1 до ' + n + ' и нажмите «Принять» — основной экран перейдёт к этой строке.'
        : 'На основном экране сейчас нет списка треков — откройте «Моя музыка» или альбом.';
    }
    if (inp) {
      inp.max = n ? String(n) : '';
      inp.placeholder = n ? '1–' + n : 'Номер';
    }
    if (btn) btn.disabled = !n;
  }

  function renderClientPanel() {
    var el = $('#clientPanel');
    if (!el) return;
    el.innerHTML =
      '<div class="cp-top"><div class="cp-top-inner"><div class="cp-top-title">Поиск и переход</div>' +
      '<button class="cp-close" id="cpClose" title="Закрыть" aria-label="Закрыть">' + ic('close16') + '</button></div></div>' +
      '<div class="cp-scroll"><div class="cp-inner">' +
      '<div class="card section-card cp-card">' +
      '<div class="section-title">Поиск по названию или исполнителю</div>' +
      '<div class="msearch cp-search"><span class="msearch-ico svg-ico">' + ic('search') + '</span>' +
      '<input id="cpSearch" type="text" placeholder="Название или исполнитель…" autocomplete="off" autocorrect="off" spellcheck="false" value="' + esc(state.cpQuery) + '">' +
      '<button class="msearch-clear svg-ico" id="cpClear" title="Очистить" aria-label="Очистить"' + (state.cpQuery ? '' : ' hidden') + '>' + ic('clear') + '</button>' +
      '</div><div class="cp-results" id="cpResults"></div></div>' +
      '<div class="card section-card cp-card">' +
      '<div class="section-title">Перейти к треку по номеру</div>' +
      '<div class="cp-pos-hint" id="cpPosHint"></div>' +
      '<div class="cp-pos-row">' +
      '<div class="cp-pos-field"><input id="cpPos" type="text" inputmode="numeric" autocomplete="off" placeholder="Номер" value="' + esc(state.cpPos) + '"></div>' +
      '<button class="btn-primary cp-pos-btn" id="cpGo">Принять</button>' +
      '</div></div>' +
      '</div></div>';
    renderClientPanelResults();
    renderClientPanelPos();
  }

  var cpCloseTimer = null;
  var cpIgnoreClickUntil = 0;

  function openClientPanel() {
    if (!IS_CLIENT) return;
    if (state.ctx) closeCtx();
    var el = $('#clientPanel');
    if (!el) return;
    if (cpCloseTimer) { clearTimeout(cpCloseTimer); cpCloseTimer = null; }
    state.clientPanelOpen = true;
    state.cpQuery = '';
    state.cpPos = '';
    renderClientPanel();
    el.hidden = false;
    document.body.classList.add('cp-open');
    // Панель выезжает справа, как шторка: сначала показываем её за правым краем (без cp-in),
    // форсируем перерисовку и затем добавляем cp-in — срабатывает CSS-переход transform.
    el.classList.remove('cp-drag');
    el.style.transform = '';
    void el.offsetWidth;
    el.classList.add('cp-in');
  }

  function closeClientPanel() {
    if (!state.clientPanelOpen) return;
    state.clientPanelOpen = false;
    state.cpQuery = '';
    state.cpPos = '';
    var el = $('#clientPanel');
    if (!el) return;
    if (document.activeElement && el.contains(document.activeElement)) document.activeElement.blur();
    document.body.classList.remove('cp-open');
    // Если панель тянули пальцем — снимаем inline-сдвиг и класс перетаскивания; переход
    // transform плавно доведёт её от текущего положения за правый край.
    el.classList.remove('cp-drag');
    el.style.transform = '';
    el.classList.remove('cp-in');
    // Скрываем панель только после того, как она уехала за край (или по таймеру-страховке).
    var finish = function () {
      if (cpCloseTimer) { clearTimeout(cpCloseTimer); cpCloseTimer = null; }
      if (state.clientPanelOpen) return; // успели открыть заново
      el.hidden = true;
      el.innerHTML = '';
    };
    var onEnd = function (e) {
      if (e.target !== el || e.propertyName !== 'transform') return;
      el.removeEventListener('transitionend', onEnd);
      finish();
    };
    el.addEventListener('transitionend', onEnd);
    cpCloseTimer = setTimeout(function () {
      el.removeEventListener('transitionend', onEnd);
      finish();
    }, 360);
  }

  function goToMainTrack(id) {
    var sel = '#content .track-row[data-id="' + id + '"]';
    if (!document.querySelector(sel)) { toast('Трек не найден в текущем списке'); return; }
    closeClientPanel();
    requestAnimationFrame(function () {
      var el = document.querySelector(sel);
      if (!el) return;
      try { el.scrollIntoView({ block: 'center', behavior: 'smooth' }); } catch (e) { el.scrollIntoView(); }
      el.classList.add('cp-flash');
      setTimeout(function () { el.classList.remove('cp-flash'); }, 1900);
    });
  }

  function cpGoToPos() {
    var ids = cpCurrentListIds();
    if (!ids.length) { toast('Нет списка треков на экране'); return; }
    var inp = $('#cpPos');
    var raw = inp ? String(inp.value).replace(/[^0-9]/g, '') : '';
    var v = parseInt(raw, 10);
    if (!v || v < 1 || v > ids.length) {
      toast('Введите номер от 1 до ' + ids.length);
      if (inp) inp.focus();
      return;
    }
    goToMainTrack(ids[v - 1]);
  }

  function onClientPanelClick(t) {
    if (Date.now() < cpIgnoreClickUntil) return; // закрыли свайпом — не считаем это кликом по строке
    if (t.closest('#cpClose')) { closeClientPanel(); return; }
    if (t.closest('#cpClear')) {
      state.cpQuery = '';
      var inp = $('#cpSearch');
      if (inp) { inp.value = ''; inp.focus(); }
      var cl = $('#cpClear'); if (cl) cl.hidden = true;
      renderClientPanelResults();
      return;
    }
    if (t.closest('#cpGo')) { cpGoToPos(); return; }
    if (t.closest('#cpResults .tr-more, #cpResults .tr-act, #cpResults .tr-progress')) return;
    var row = t.closest('#cpResults .track-row[data-id]');
    if (row) { goToMainTrack(row.dataset.id); return; }
  }

  function setupClientPanel() {
    var sbtn = $('#pSettings');
    if (sbtn) sbtn.innerHTML = ic('settings');
    if (!IS_CLIENT) return;
    var start = null; // свайп от правого края — открыть шторку
    var drag = null;  // перетаскивание открытой шторки вправо — закрыть
    var cpEl = function () { return $('#clientPanel'); };

    document.addEventListener('touchstart', function (e) {
      start = null;
      if (e.touches.length !== 1) { drag = null; return; }
      var p = e.touches[0];
      var t = e.target;
      var el = cpEl();
      if (state.clientPanelOpen && el) {
        // Закрытие шторки свайпом слева направо: тянем её за пальцем, как настоящую шторку.
        // Поля ввода и кнопки исключены — там палец работает с текстом/нажатием.
        if (!el.contains(t) || (t instanceof Element && t.closest('input, textarea, button, .cp-pos-field'))) return;
        drag = { id: p.identifier, x: p.clientX, y: p.clientY, dx: 0, t0: Date.now(), active: false };
        return;
      }
      if (t instanceof Element && t.closest('.overlay, .ctx-menu, input')) return;
      // Свайп от правого края к центру экрана.
      if (p.clientX >= window.innerWidth - 32) start = { id: p.identifier, x: p.clientX, y: p.clientY };
    }, { passive: true });

    document.addEventListener('touchmove', function (e) {
      if (drag) {
        for (var j = 0; j < e.touches.length; j++) {
          var tp = e.touches[j];
          if (tp.identifier !== drag.id) continue;
          var ddx = tp.clientX - drag.x, ddy = tp.clientY - drag.y;
          if (!drag.active) {
            // Вертикальный жест — это прокрутка списка, отдаём его странице.
            if (Math.abs(ddy) > 12 && Math.abs(ddy) > Math.abs(ddx)) { drag = null; return; }
            if (ddx > 10 && ddx > Math.abs(ddy) * 1.2) {
              drag.active = true;
              var de = cpEl();
              if (de) de.classList.add('cp-drag');
            }
          }
          if (drag.active) {
            drag.dx = Math.max(0, ddx);
            var de2 = cpEl();
            if (de2) de2.style.transform = 'translateX(' + drag.dx + 'px)';
            if (e.cancelable) e.preventDefault();
          }
          break;
        }
        return;
      }
      if (!start) return;
      for (var i = 0; i < e.touches.length; i++) {
        var p = e.touches[i];
        if (p.identifier !== start.id) continue;
        var dx = p.clientX - start.x, dy = p.clientY - start.y;
        if (dx <= -48 && Math.abs(dy) < 70 && -dx > Math.abs(dy) * 1.2) {
          start = null;
          openClientPanel();
        } else if (dx > 16 || Math.abs(dy) > 100) {
          start = null;
        }
        break;
      }
    }, { passive: false });

    document.addEventListener('touchend', function () {
      if (drag) {
        var d = drag;
        drag = null;
        var el = cpEl();
        if (d.active && el) {
          el.classList.remove('cp-drag');
          el.style.transform = '';
          var elapsed = Math.max(1, Date.now() - d.t0);
          var vel = d.dx / elapsed; // px/мс
          // Закрываем, если протянули достаточно далеко или резко махнули вправо;
          // иначе шторка плавно возвращается на место (класс cp-in остаётся).
          var far = Math.min((window.innerWidth || 0) * 0.3, 160);
          if (d.dx > far || (d.dx > 36 && vel > 0.45)) {
            cpIgnoreClickUntil = Date.now() + 400;
            closeClientPanel();
          }
        }
        return;
      }
      start = null;
    }, { passive: true });

    document.addEventListener('touchcancel', function () {
      if (drag) {
        var el = cpEl();
        if (el) { el.classList.remove('cp-drag'); el.style.transform = ''; }
        drag = null;
      }
      start = null;
    }, { passive: true });
    // Шторка метаданных: тянется вниз за пальцем и закрывается, если потянуть достаточно далеко.
    // Если содержимое прокручено (scrollTop > 0), свайп сначала прокручивает его вверх.
    var dDrag = null;
    document.addEventListener('touchstart', function (e) {
      dDrag = null;
      if (!state.playerExpanded || e.touches.length !== 1) return;
      var p = e.touches[0];
      var t = e.target;
      if (!(t instanceof Element) || !t.closest('#pDetails')) return;
      var det = $('#pDetails');
      if (!det) return;
      dDrag = { id: p.identifier, x: p.clientX, y: p.clientY, dy: 0, t0: Date.now(), active: false };
    }, { passive: true });

    document.addEventListener('touchmove', function (e) {
      if (!dDrag) return;
      for (var i = 0; i < e.touches.length; i++) {
        var tp = e.touches[i];
        if (tp.identifier !== dDrag.id) continue;
        var dx = tp.clientX - dDrag.x, dy = tp.clientY - dDrag.y;
        var det = $('#pDetails');
        if (!det) { dDrag = null; return; }
        if (!dDrag.active) {
          // Горизонтальное движение или прокрутка вниз (палец вверх) — отдаём браузеру.
          if (Math.abs(dx) > Math.abs(dy) && Math.abs(dx) > 8) { dDrag = null; return; }
          if (dy < -6) { dDrag = null; return; }
          if (dy > 8 && det.scrollTop <= 0) {
            dDrag.active = true;
            det.classList.add('d-drag');
          }
        }
        if (dDrag.active) {
          dDrag.dy = Math.max(0, dy);
          det.style.transform = 'translateY(' + dDrag.dy + 'px)';
          if (e.cancelable) e.preventDefault();
        }
        break;
      }
    }, { passive: false });

    document.addEventListener('touchend', function () {
      if (!dDrag) return;
      var d = dDrag;
      dDrag = null;
      var det = $('#pDetails');
      if (!det || !d.active) return;
      det.classList.remove('d-drag');
      det.style.transform = '';
      var elapsed = Math.max(1, Date.now() - d.t0);
      var vel = d.dy / elapsed;
      var far = Math.min((window.innerHeight || 0) * 0.14, 90);
      if (d.dy > far || (d.dy > 24 && vel > 0.45)) setPlayerExpanded(false);
    }, { passive: true });

    document.addEventListener('touchcancel', function () {
      if (!dDrag) return;
      var det = $('#pDetails');
      if (det && dDrag.active) { det.classList.remove('d-drag'); det.style.transform = ''; }
      dDrag = null;
    }, { passive: true });

    window.vkmlBack = function () {
      if (state.ctx) { closeCtx(); return true; }
      if (state.clientPanelOpen) { closeClientPanel(); return true; }
      if (state.playerExpanded) { setPlayerExpanded(false); return true; }
      return false;
    };
  }

  // ---------- Старт ----------

  function init() {
    setupClientPanel();
    if (IS_CLIENT) { refreshOnlineClasses(); pollStatus(); }
    loadPrefs();
    applyVolume();
    setupMediaSession();
    // начальная позиция громкости до отрисовки
    renderProgressDom();
    updateProgress(0, 0);
    updateNowPlaying(true);
    renderTransport();
    renderContent();

    var hash = location.hash || '';
    var m = /^#\/album\/([0-9a-f]+)$/.exec(hash);
    loadLibrary().then(function () {
      if (m) { state.view = { type: 'album' }; state.albumId = m[1]; renderContent(); }
    });
    window.addEventListener('hashchange', applyHash);
    document.addEventListener('visibilitychange', function () {
      if (!document.hidden) {
        if (IS_CLIENT) pollStatus();
        if (Date.now() - state.lastRefreshAt > 5000 && !state.loadingLib) loadLibrary({ silent: true });
      }
    });
    setInterval(pollVersion, 8000);
    if (IS_CLIENT) setInterval(pollStatus, 3000);
    window.addEventListener('beforeunload', savePrefs);
    window.addEventListener('pagehide', savePrefs);
    document.addEventListener('scroll', function () { if (state.ctx) closeCtx(); }, true);
    window.addEventListener('resize', function () { if (state.ctx) closeCtx(); });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init); else init();
})();
