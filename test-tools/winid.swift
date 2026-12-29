import CoreGraphics
import Foundation
let p = Int(CommandLine.arguments[1])!
let l = CGWindowListCopyWindowInfo([.optionAll], kCGNullWindowID) as! [[String:Any]]
var best=(0.0,0)
for w in l where (w["kCGWindowOwnerPID"] as? Int)==p && (w["kCGWindowName"] as? String ?? "") != "" { let b=w["kCGWindowBounds"] as! [String:Any]; let a=(b["Height"] as! Double)*(b["Width"] as! Double); if a>best.0 { best=(a,w["kCGWindowNumber"] as! Int) } }
print(best.1)
