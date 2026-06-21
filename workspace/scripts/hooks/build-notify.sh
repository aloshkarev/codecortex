#!/bin/bash
# Stop: Build Notify hook
# Sends a system notification when a task completes.

TASK_SUMMARY=$1
[ -z "$TASK_SUMMARY" ] && TASK_SUMMARY="AI Task Completed"

echo "Running stop:build-notify..."

if [[ "$OSTYPE" == "darwin"* ]]; then
    # macOS notification
    osascript -e "display notification \"$TASK_SUMMARY\" with title \"AI Config Sync\""
elif [[ "$OSTYPE" == "linux-gnu"* ]]; then
    # Linux (notify-send)
    if command -v notify-send > /dev/null; then
        notify-send "AI Config Sync" "$TASK_SUMMARY"
    fi
fi

echo "Notification sent: $TASK_SUMMARY"
exit 0
