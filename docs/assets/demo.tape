# README 데모: `vhs docs/assets/demo.tape`. AWS_ENDPOINT_URL 로 가짜 RDS·CloudWatch 응답을 주는 서버를 가리키고 녹화했다
Output demo.gif
Set Width 1160
Set Height 470
Set FontSize 19
Set FontFamily "MesloLGLDZ Nerd Font Mono"
Set Padding 24
Set Theme "Catppuccin Mocha"
Set TypingSpeed 32ms
Set Shell bash
Hide
Type `export PS1='\[\e[1;32m\]$\[\e[0m\] ' && clear` Enter
Sleep 500ms
Show
Type "export APP_AWS__REGION=us-east-1" Enter
Type "export APP_TARGET__TAG_KEY=env APP_TARGET__TAG_VALUE=prd" Enter
Type "cargo run --release > exporter.log 2>&1 &" Enter
Sleep 4s
Type "curl -s localhost:9043/metrics | grep -E '^rds_(cpuutil|databaseconn)'" Enter
Sleep 5s
Hide
Type "kill %1" Enter
Sleep 300ms
