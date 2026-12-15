// vphone-android: desktop main.swift plus the environment libcurl needs on Android.
import ArgumentParser
import Foundation

signal(SIGPIPE, SIG_IGN)
// Stdout is the step's log file here, which libc would buffer by the block: a tool that Android
// kills would lose its last lines, and the log would stop short of where it really was.
setvbuf(stdout, nil, _IOLBF, 0)
vphoneAndroidPrepareEnvironment()
VPhoneCommand.main()
