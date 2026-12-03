# Records demo.gif with VHS (https://github.com/charmbracelet/vhs): `vhs demo.tape`.
#
# Record it against a Docker that holds only demo containers, not your own: the GIF is public. The script
# tools/gravar-demo.sh of the development repository does that with docker-in-docker; by hand, start a few harmless
# containers (e.g. a Compose project with nginx, postgres and redis), make `bitacle-node` reachable in the PATH and
# point it at that daemon.
#
# Each line is "type this", "press that" or "wait": change the Sleep times if it goes too fast.

Output demo.gif

Set Shell "bash"
Set FontSize 16
Set Width 1280
Set Height 720
Set Padding 12
Set TypingSpeed 50ms
Set Theme "nord"

Hide
Type "clear"
Enter
Show

# Start: the containers table, with the detail panel below.
Type "bitacle-node --lang en --theme nord"
Enter
Sleep 3s

# Move through the containers: the panel follows the selection.
Down
Sleep 1s
Down
Sleep 1.5s

# The views of the panel: , and . go through Inspect, Logs, Stats and Processes.
Type "."
Sleep 2.5s
Type "."
Sleep 3s
Type "."
Sleep 2s
Type ","
Type ","
Sleep 1s

# Filter the table.
Type "/"
Sleep 0.5s
Type "web"
Sleep 1s
Enter
Sleep 1.5s
Escape
Sleep 1s

# Jump to the image of the selected container, then back.
Type "i"
Sleep 2s
Backspace
Sleep 1s

# The tabs: [ and ] go through them.
Type "]"
Sleep 1.5s
Type "]"
Sleep 1.5s
Type "["
Type "["
Sleep 1s

# The actions of the selected element.
Type "x"
Sleep 2.5s
Escape
Sleep 0.5s

# The general menu: everything that can be done now.
Type "m"
Sleep 3s
Escape
Sleep 0.5s

# Group actions on a Compose project.
Type "b"
Sleep 2.5s
Escape
Sleep 0.5s

# Color themes, previewed under the cursor; Esc keeps the current one.
Type "Y"
Sleep 1s
Down
Sleep 1s
Down
Sleep 1s
Down
Sleep 1s
Escape
Sleep 0.5s

# The servers to connect to.
Type "O"
Sleep 2s
Escape
Sleep 0.5s

# The help.
Type "h"
Sleep 3s
Escape
Sleep 1s

Type "q"
Sleep 1s
