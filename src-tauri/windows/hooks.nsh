; Installer hooks (tauri.conf.json: bundle.windows.nsis.installerHooks)
;
; WebView2, which draws the launcher's window. Tauri's own installer step only
; reads one registry value (the Edge updater's version number), and when it
; does not find it, it downloads the WebView2 installer and stops the whole
; install if that download fails. So a PC where WebView2 works but that value
; is missing could not install the launcher at all (issue #134).
;
; webviewInstallMode is "skip" and this step replaces Tauri's:
; 1. the same registry value, Microsoft's documented check;
; 2. if it is not there, the installed launcher itself is asked
;    (`--has-webview2`): it finds WebView2 the way its window will;
; 3. only if both say no, the installer downloads WebView2 and installs it,
;    and if that fails it says so and goes on: the launcher then explains how
;    to get WebView2 when it starts (hub-core webview.rs).
; Updates (/UPDATE) skip all of this, as Tauri's step did.

!define NICO_WEBVIEW2_GUID "{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
!define NICO_WEBVIEW2_SETUP "$TEMP\MicrosoftEdgeWebview2Setup.exe"

Var NicoWebView2
Var NicoWebView2Exit

!macro NICO_WEBVIEW2_FROM_REGISTRY ROOT KEY
  ${If} $NicoWebView2 == ""
    ReadRegStr $NicoWebView2 ${ROOT} "${KEY}\Microsoft\EdgeUpdate\Clients\${NICO_WEBVIEW2_GUID}" "pv"
    ; 0.0.0.0 is what an uninstalled WebView2 leaves behind
    ${If} $NicoWebView2 == "0.0.0.0"
      StrCpy $NicoWebView2 ""
    ${EndIf}
  ${EndIf}
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $UpdateMode <> 1
    StrCpy $NicoWebView2 ""
    !insertmacro NICO_WEBVIEW2_FROM_REGISTRY HKLM "SOFTWARE\WOW6432Node"
    !insertmacro NICO_WEBVIEW2_FROM_REGISTRY HKLM "SOFTWARE"
    !insertmacro NICO_WEBVIEW2_FROM_REGISTRY HKCU "SOFTWARE"

    ${If} $NicoWebView2 == ""
      StrCpy $NicoWebView2Exit "not started"
      ClearErrors
      ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --has-webview2' $NicoWebView2Exit
      ${IfNot} ${Errors}
      ${AndIf} $NicoWebView2Exit == 0
        StrCpy $NicoWebView2 "found by NicoLauncher"
      ${EndIf}
    ${EndIf}

    ${If} $NicoWebView2 != ""
      DetailPrint "WebView2 is installed ($NicoWebView2)."
    ${Else}
      DetailPrint "WebView2 is not installed. Downloading it from Microsoft..."
      Delete "${NICO_WEBVIEW2_SETUP}"
      NSISdl::download "https://go.microsoft.com/fwlink/p/?LinkId=2124703" "${NICO_WEBVIEW2_SETUP}"
      Pop $NicoWebView2Exit
      ${If} $NicoWebView2Exit == "success"
        DetailPrint "Installing WebView2..."
        ClearErrors
        ExecWait '"${NICO_WEBVIEW2_SETUP}" /silent /install' $NicoWebView2Exit
        ${If} ${Errors}
          StrCpy $NicoWebView2Exit "could not start its installer"
        ${ElseIf} $NicoWebView2Exit == 0
          StrCpy $NicoWebView2Exit "success"
          DetailPrint "WebView2 installed."
        ${Else}
          StrCpy $NicoWebView2Exit "its installer ended with code $NicoWebView2Exit"
        ${EndIf}
        Delete "${NICO_WEBVIEW2_SETUP}"
      ${Else}
        StrCpy $NicoWebView2Exit "download failed: $NicoWebView2Exit"
      ${EndIf}
      ${If} $NicoWebView2Exit != "success"
        DetailPrint "WebView2 could not be installed ($NicoWebView2Exit)."
        MessageBox MB_ICONEXCLAMATION|MB_OK "NicoLauncher needs Microsoft Edge WebView2, and it could not be installed now ($NicoWebView2Exit).$\r$\n$\r$\nNicoLauncher is installed anyway. If WebView2 is still missing when it starts, it will tell you how to get it." /SD IDOK
      ${EndIf}
    ${EndIf}
  ${EndIf}
!macroend
