using System;
using System.ComponentModel;
using System.Runtime.InteropServices;
using System.Threading;

public static class CalendarTouch
{
    [StructLayout(LayoutKind.Sequential)]
    struct Point { public int x, y; }

    [StructLayout(LayoutKind.Sequential)]
    struct Rect { public int left, top, right, bottom; }

    [StructLayout(LayoutKind.Sequential)]
    struct PointerInfo
    {
        public uint type, id, frame, flags;
        public IntPtr source, window;
        public Point pixel, himetric, pixelRaw, himetricRaw;
        public uint time, history;
        public int inputData;
        public uint keyStates;
        public ulong performanceCount;
        public uint buttonChange;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct TouchInfo
    {
        public PointerInfo pointer;
        public uint flags, mask;
        public Rect contact, rawContact;
        public uint orientation, pressure;
    }

    const uint Touch = 2;
    const uint NoTouchFeedback = 3;
    const uint ContactArea = 1;
    const uint InRange = 0x2;
    const uint InContact = 0x4;
    const uint Down = 0x10000;
    const uint Up = 0x40000;

    [DllImport("user32.dll", SetLastError = true)]
    static extern bool InitializeTouchInjection(uint maxCount, uint feedback);

    [DllImport("user32.dll", SetLastError = true)]
    static extern bool InjectTouchInput(uint count, ref TouchInfo contact);

    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr window);

    static void Check(bool success, string operation)
    {
        if (success) return;
        int error = Marshal.GetLastWin32Error();
        throw new Win32Exception(error, operation + " failed with Win32 error " + error);
    }

    public static void Initialize() { Check(InitializeTouchInjection(1, NoTouchFeedback), "Initialize"); }

    public static void Tap(int x, int y)
    {
        var contact = new TouchInfo
        {
            pointer = new PointerInfo
            {
                type = Touch,
                // The one-contact injector accepts contact index zero.
                id = 0,
                flags = Down | InRange | InContact,
                pixel = new Point { x = x, y = y }
            },
            mask = ContactArea,
            contact = new Rect { left = x - 2, top = y - 2, right = x + 2, bottom = y + 2 }
        };
        Check(InjectTouchInput(1, ref contact), "Touch down");
        Thread.Sleep(65);
        contact.pointer.flags = Up;
        Check(InjectTouchInput(1, ref contact), "Touch up");
    }
}
