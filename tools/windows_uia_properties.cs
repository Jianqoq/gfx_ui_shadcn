
// Public Windows UIA COM prefixes expose properties the older managed API does not
// register, including FullDescription and AriaRole. Unused prefix slots preserve
// the official vtable order; only the declared typed methods below are invoked.
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace ShadcnPlatformUia {
    [ComImport, Guid("30cbe57d-d9d0-452a-ab13-7ac5ac4825ee"),
     InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Automation {
        void CompareElements(); void CompareRuntimeIds(); void GetRootElement();
        Element ElementFromHandle(IntPtr window);
        void ElementFromPoint(); void GetFocusedElement(); void GetRootElementBuildCache();
        void ElementFromHandleBuildCache(); void ElementFromPointBuildCache();
        void GetFocusedElementBuildCache(); void CreateTreeWalker();
        void ControlViewWalker(); void ContentViewWalker(); void RawViewWalker();
        void RawViewCondition(); void ControlViewCondition(); void ContentViewCondition();
        void CreateCacheRequest();
        Condition CreateTrueCondition();
    }
    [ComImport, Guid("352ffba8-0973-437c-a61f-f64cafd81df9"),
     InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Condition {}
    [ComImport, Guid("d22108aa-8ac5-49a5-837b-37bbb3d7591e"),
     InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Element {
        void SetFocus(); void GetRuntimeId(); void FindFirst();
        Elements FindAll(int scope, Condition condition);
        void FindFirstBuildCache(); void FindAllBuildCache(); void BuildUpdatedCache();
        [return: MarshalAs(UnmanagedType.Struct)]
        object GetCurrentPropertyValue(int property);
    }
    [ComImport, Guid("14314595-b4bc-4055-95f2-58f2e42c9855"),
     InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface Elements {
        int Length();
        Element GetElement(int index);
    }
    public static class Reader {
        static string Text(Element element, int property) {
            var value = element.GetCurrentPropertyValue(property);
            if (value is string text) return text;
            if (value == null) return "";
            throw new InvalidOperationException("UIA text property " + property + " is not a string");
        }
        public static List<Dictionary<string, object>> Read(IntPtr window, int processId) {
            var type = Type.GetTypeFromCLSID(new Guid("ff48dba4-60ef-4201-aa87-54103eef594e"));
            var automation = (Automation)Activator.CreateInstance(type);
            var root = automation.ElementFromHandle(window);
            // TreeScope.Descendants = 4. Never enumerate the user's desktop.
            var nodes = root.FindAll(4, automation.CreateTrueCondition());
            var output = new List<Dictionary<string, object>>();
            for (var i = 0; i < nodes.Length(); i++) {
                var node = nodes.GetElement(i);
                if ((int)node.GetCurrentPropertyValue(30002) != processId)
                    throw new InvalidOperationException("UIA child belongs to another process");
                output.Add(new Dictionary<string, object> {
                    ["id"] = Text(node, 30011),
                    ["control_type"] = (int)node.GetCurrentPropertyValue(30003),
                    ["name"] = Text(node, 30005),
                    ["help"] = Text(node, 30013),
                    ["aria_role"] = Text(node, 30101),
                    ["aria_properties"] = Text(node, 30102),
                    ["full_description"] = Text(node, 30159)
                });
            }
            return output;
        }
    }
}
