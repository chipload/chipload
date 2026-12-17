# The playback bar under the canvas (crates/chipload-gui/src/app/playback.rs).

playback-play-hover = 按所选速度回放程序

# The readout under the slider, its pieces separated by " · ".
# $time and $total: durations, e.g. "12 min 30 s of 41 min".
playback-time-of = { $time } / { $total }
# $operation: the operation's number and name, e.g. "Operation 3 (Outline)".
playback-operation-copy = { $operation }，实例 { $copy }
# $position: where the tool is, e.g. "X 10.000 Y 5.000 Z -2.000 mm".
playback-rapid = { $position }，快移
# $feed: the feed rate, a number in the display units.
playback-cutting = { $position }，F { $feed }，切削中
