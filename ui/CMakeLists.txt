cmake_minimum_required(VERSION 3.22)
project(max-monitor LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)
set(CMAKE_AUTORCC ON)

find_package(Qt6 REQUIRED COMPONENTS Core Gui Quick QuickControls2 Widgets DBus Svg Test)

set(CORE_LIB "${CMAKE_CURRENT_SOURCE_DIR}/../core/target/release/libmax_monitor_core.a")
set(CORE_INCLUDE "${CMAKE_CURRENT_SOURCE_DIR}/../core/include")

qt_add_executable(max-monitor
    src/main.cpp
    src/ThemeBridge.h
    src/ThemeBridge.cpp
    src/MonitorBridge.h
    src/MonitorBridge.cpp
    resources.qrc
)

target_include_directories(max-monitor PRIVATE ${CORE_INCLUDE} src)
target_link_libraries(max-monitor PRIVATE
    Qt6::Core
    Qt6::Gui
    Qt6::Quick
    Qt6::QuickControls2
    Qt6::Widgets
    Qt6::DBus
    Qt6::Svg
    ${CORE_LIB}
    pthread
    dl
    m
)

# Unit tests for C++ filter/theme logic
enable_testing()
qt_add_executable(max-monitor-ui-tests
    tests/test_ui_logic.cpp
    src/ThemeBridge.h
    src/ThemeBridge.cpp
    src/MonitorBridge.h
    src/MonitorBridge.cpp
)
target_include_directories(max-monitor-ui-tests PRIVATE ${CORE_INCLUDE} src)
target_link_libraries(max-monitor-ui-tests PRIVATE
    Qt6::Core
    Qt6::Gui
    Qt6::Widgets
    Qt6::DBus
    Qt6::Test
    ${CORE_LIB}
    pthread
    dl
    m
)
add_test(NAME ui_logic_tests COMMAND max-monitor-ui-tests)
