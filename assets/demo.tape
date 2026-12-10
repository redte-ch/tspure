Output assets/demo.gif

Set Shell "bash"
Set Theme "nord"
Set FontSize 20
Set Width 1440
Set Height 420
Set Padding 36
Set TypingSpeed 55ms
Set CursorBlink false

Hide
Type "cd assets/demo && export NODE_PATH=$PWD/../../node_modules PATH=$PWD/../../target/release:$PATH PS1='$ ' && clear"
Enter
Show

Sleep 600ms
Type "tspure"
Sleep 400ms
Enter
Sleep 3500ms

Enter
Type "tspure src/domain/rules.pure.ts"
Sleep 400ms
Enter
Sleep 3s
