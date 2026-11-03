#include <flutter/dart_project.h>
#include <flutter/flutter_view_controller.h>
#include <flutter_windows.h>
#include <windows.h>

#include "flutter_window.h"
#include "utils.h"

int APIENTRY wWinMain(_In_ HINSTANCE instance, _In_opt_ HINSTANCE prev,
                      _In_ wchar_t *command_line, _In_ int show_command) {
  // Attach to console when present (e.g., 'flutter run') or create a
  // new console when running with a debugger.
  if (!::AttachConsole(ATTACH_PARENT_PROCESS) && ::IsDebuggerPresent()) {
    CreateAndAttachConsole();
  }

  // Initialize COM, so that it is available for use in the library and/or
  // plugins.
  ::CoInitializeEx(nullptr, COINIT_APARTMENTTHREADED);

  flutter::DartProject project(L"data");

  std::vector<std::string> command_line_arguments =
      GetCommandLineArguments();

  project.set_dart_entrypoint_arguments(std::move(command_line_arguments));

  FlutterWindow window(project);
  Win32Window::Point origin(10, 10);
  Win32Window::Size size(1280, 800);
  if (!window.Create(L"Trellis Card", origin, size)) {
    return EXIT_FAILURE;
  }
  // Create() scales by the monitor DPI, so the physical window may exceed the
  // work area on high-DPI screens. Shrink it after creation, in physical px.
  HWND hwnd = window.GetHandle();
  HMONITOR monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
  MONITORINFO monitor_info = {sizeof(monitor_info)};
  GetMonitorInfo(monitor, &monitor_info);
  RECT window_rect;
  GetWindowRect(hwnd, &window_rect);
  int window_width = window_rect.right - window_rect.left;
  int window_height = window_rect.bottom - window_rect.top;
  const int max_width =
      (monitor_info.rcWork.right - monitor_info.rcWork.left) - 40;
  const int max_height =
      (monitor_info.rcWork.bottom - monitor_info.rcWork.top) - 40;
  if (window_width > max_width) window_width = max_width;
  if (window_height > max_height) window_height = max_height;
  if (window_width != window_rect.right - window_rect.left ||
      window_height != window_rect.bottom - window_rect.top) {
    SetWindowPos(hwnd, nullptr, 0, 0, window_width, window_height,
                 SWP_NOMOVE | SWP_NOZORDER);
  }
  window.SetQuitOnClose(true);

  ::MSG msg;
  while (::GetMessage(&msg, nullptr, 0, 0)) {
    ::TranslateMessage(&msg);
    ::DispatchMessage(&msg);
  }

  ::CoUninitialize();
  return EXIT_SUCCESS;
}
