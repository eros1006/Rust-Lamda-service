import json
import glob
import os

# Define the paths
workspace_folder = "/Users/thorstenwalther/repository/lambda-rust"
analytics_event_parser_folder = os.path.join(workspace_folder, "analytics_event_parser")
deps_folder = os.path.join(analytics_event_parser_folder, "target/debug/deps")
launch_json_path = os.path.join(".vscode", "launch.json")

# Find the latest test executable
test_executables = glob.glob(os.path.join(deps_folder, "analytics_event_parser-*"))
if not test_executables:
    print("No test executables found. Make sure you have built the tests.")
    exit(1)

# Assuming there's only one match
test_executable = test_executables[0]

# Load the existing launch.json
with open(launch_json_path, 'r') as file:
    launch_json = json.load(file)

# Update the program path
launch_json["configurations"][0]["program"] = test_executable

# Save the updated launch.json
with open(launch_json_path, 'w') as file:
    json.dump(launch_json, file, indent=4)

print(f"launch.json updated with the new test executable path: {test_executable}")
