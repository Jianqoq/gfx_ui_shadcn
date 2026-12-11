using System;
using System.ComponentModel;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Threading;

public static class WindowsTouch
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

    [StructLayout(LayoutKind.Sequential)]
    struct MouseInput
    {
        public int dx, dy;
        public uint mouseData, flags, time;
        public UIntPtr extraInfo;
    }

    [StructLayout(LayoutKind.Sequential)]
    struct MouseInputEvent
    {
        public uint type;
        public MouseInput mouse;
    }

    [DllImport("user32.dll", SetLastError = true)]
    static extern uint SendInput(uint count, [In] MouseInputEvent[] events, int size);
    [DllImport("user32.dll")]
    static extern int GetSystemMetrics(int metric);

    public static void MoveMouse(int x, int y)
    {
        int left = GetSystemMetrics(76), top = GetSystemMetrics(77);
        int width = GetSystemMetrics(78), height = GetSystemMetrics(79);
        if (x < left || x >= left + width || y < top || y >= top + height)
            throw new ArgumentOutOfRangeException("Mouse target is outside the desktop");
        var input = new MouseInputEvent
        {
            type = 0,
            mouse = new MouseInput
            {
                dx = (int)(((2L * (x - left) + 1) * 32768) / width),
                dy = (int)(((2L * (y - top) + 1) * 32768) / height),
                flags = 0x0001 | 0x4000 | 0x8000,
            },
        };
        Check(SendInput(1, new[] { input }, Marshal.SizeOf(typeof(MouseInputEvent))) == 1, "Mouse move");
    }

    public static void Wheel(int horizontal, int vertical)
    {
        var input = new MouseInputEvent
        {
            type = 0,
            mouse = new MouseInput
            {
                mouseData = unchecked((uint)(horizontal != 0 ? horizontal : vertical)),
                flags = horizontal != 0 ? 0x1000u : 0x0800u,
            },
        };
        Check(SendInput(1, new[] { input }, Marshal.SizeOf(typeof(MouseInputEvent))) == 1, "Mouse wheel");
    }

    public static void ClickMouse(int x, int y)
    {
        MoveMouse(x, y);
        var click = new[] {
            new MouseInputEvent { mouse = new MouseInput { flags = 0x0002 } },
            new MouseInputEvent { mouse = new MouseInput { flags = 0x0004 } },
        };
        Check(SendInput((uint)click.Length, click, Marshal.SizeOf(typeof(MouseInputEvent))) == click.Length, "Mouse click");
    }

    public static void MouseButton(string button, bool pressed)
    {
        uint down;
        switch (button)
        {
            case "left": down = 0x0002; break;
            case "right": down = 0x0008; break;
            case "middle": down = 0x0020; break;
            default: throw new ArgumentException("Unknown mouse button", nameof(button));
        }
        var input = new MouseInputEvent { mouse = new MouseInput { flags = pressed ? down : down << 1 } };
        Check(SendInput(1, new[] { input }, Marshal.SizeOf(typeof(MouseInputEvent))) == 1, "Mouse button");
    }

    const uint Touch = 2;
    const uint NoTouchFeedback = 3;
    const uint ContactArea = 1;
    const uint InRange = 0x2;
    const uint InContact = 0x4;
    const uint Down = 0x10000;
    const uint Update = 0x20000;
    const uint Up = 0x40000;
    const int MaxFrameContacts = 4;

    [DllImport("user32.dll", SetLastError = true)]
    static extern bool InitializeTouchInjection(uint maxCount, uint feedback);

    [DllImport("user32.dll", SetLastError = true)]
    static extern bool InjectTouchInput(uint count, [In] TouchInfo[] contacts);


    [DllImport("user32.dll")]
    public static extern bool SetForegroundWindow(IntPtr window);

    [DllImport("user32.dll")]
    public static extern IntPtr GetForegroundWindow();

    [DllImport("user32.dll")]
    public static extern uint GetDpiForWindow(IntPtr window);

    [DllImport("user32.dll", SetLastError = true)]
    static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int width, int height, uint flags);

    public static void ShowFixture(IntPtr window)
    {
        const uint NoSize = 1;
        const uint NoMove = 2;
        Check(SetWindowPos(window, new IntPtr(-1), 0, 0, 0, 0, NoSize | NoMove), "Raise test window");
        SetForegroundWindow(window);
    }

    public static void ResizeFixture(IntPtr window, int width, int height)
    {
        const uint NoMove = 2;
        const uint NoZOrder = 4;
        const uint NoActivate = 16;
        Check(SetWindowPos(window, IntPtr.Zero, 0, 0, width, height, NoMove | NoZOrder | NoActivate), "Resize test window");
    }

    static void Check(bool success, string operation)
    {
        if (success) return;
        int error = Marshal.GetLastWin32Error();
        throw new Win32Exception(error, operation + " failed with Win32 error " + error);
    }

    public static void Initialize() { Check(InitializeTouchInjection(MaxFrameContacts, NoTouchFeedback), "Initialize"); }

    public static void Tap(int x, int y)
    {
        Gesture(new[] { x }, new[] { y }, 65, 0, -1, null);
    }

    public static void Swipe(int[] xs, int[] ys, int secondContactStep)
    {
        Swipe(xs, ys, secondContactStep, null);
    }

    public static void Swipe(int[] xs, int[] ys, int secondContactStep, Action beforeRelease)
    {
        if (xs.Length < 2 || xs.Length != ys.Length)
            throw new ArgumentException("A swipe needs matching x and y points");

        if (secondContactStep == 0 || secondContactStep >= xs.Length)
            throw new ArgumentException("A second contact must start during the swipe");
        Gesture(xs, ys, 20, 10, secondContactStep, beforeRelease);
    }

    public static void Trace(int[] xs, int[] ys, int interval, int hold, Action beforeRelease)
    {
        if (xs.Length == 0 || xs.Length != ys.Length || interval <= 0 || hold < 0)
            throw new ArgumentException("A touch trace needs matching coordinates and valid timing");
        Gesture(xs, ys, interval, hold, -1, beforeRelease);
    }

    public static void TimedTrace(int[] xs, int[] ys, int interval, int release)
    {
        TimedTrace(xs, ys, interval, release, null);
    }

    // Each frame lists the contacts still down as consecutive id, x, y triples.
    public static void ContactFrames(int[][] frames, Action readState)
    {
        InjectContactFrames(frames, 65, 150, readState);
    }

    public static void TimedContactFrames(int[][] frames, int interval, int release)
    {
        if (interval <= 0 || release <= 0) throw new ArgumentOutOfRangeException();
        InjectContactFrames(frames, interval, release, null);
    }

    static void InjectContactFrames(int[][] frames, int interval, int release, Action readState)
    {
        var active = new bool[MaxFrameContacts];
        var last = new TouchInfo[MaxFrameContacts];
        var frame = new TouchInfo[MaxFrameContacts];
        var start = Stopwatch.GetTimestamp();
        int sent = 0;
        try
        {
            foreach (var points in frames)
            {
                var present = new bool[MaxFrameContacts];
                uint count = 0;
                for (int i = 0; i < points.Length; i += 3)
                {
                    int id = points[i];
                    if (id < 0 || id >= active.Length || present[id])
                        throw new ArgumentException("Invalid contact ID in frame");
                    present[id] = true;
                    frame[count++] = Contact((uint)id, InRange | InContact | (active[id] ? Update : Down),
                        points[i + 1], points[i + 2]);
                }
                for (int id = 0; id < active.Length; id++)
                {
                    if (active[id] && !present[id])
                    {
                        frame[count] = last[id];
                        frame[count++].pointer.flags = Up;
                    }
                }
                if (count > 0)
                {
                    if (readState == null)
                        frame[0].pointer.performanceCount = (ulong)WaitForSample(start, sent * interval);
                    Check(InjectTouchInput(count, frame), "Touch contacts");
                    sent++;
                }
                for (int i = 0; i < count; i++) last[frame[i].pointer.id] = frame[i];
                active = present;
                if (readState != null)
                {
                    Thread.Sleep(interval);
                    readState();
                }
            }
            if (readState != null) Thread.Sleep(release);
        }
        finally
        {
            uint count = 0;
            for (int id = 0; id < active.Length; id++)
            {
                if (!active[id]) continue;
                frame[count] = last[id];
                frame[count++].pointer.flags = Up;
            }
            if (count > 0)
            {
                if (readState == null)
                    frame[0].pointer.performanceCount = (ulong)WaitForSample(start, (sent - 1) * interval + release);
                Check(InjectTouchInput(count, frame), "Touch contacts up");
            }
        }
    }

    public static void TimedTrace(int[] xs, int[] ys, int interval, int release, Action beforeRelease)
    {
        if (xs.Length < 2 || xs.Length != ys.Length || interval <= 0 || release <= 0)
            throw new ArgumentException("A timed trace needs matching coordinates and valid timing");

        var frame = new TouchInfo[1];
        var start = Stopwatch.GetTimestamp();
        int sent = 0;
        try
        {
            for (int i = 0; i < xs.Length; i++)
            {
                frame[0] = Contact(0, InRange | InContact | (i == 0 ? Down : Update), xs[i], ys[i]);
                frame[0].pointer.performanceCount = (ulong)WaitForSample(start, i * interval);
                Check(InjectTouchInput(1, frame), "Timed touch sample");
                sent++;
            }
            if (beforeRelease != null) beforeRelease();
        }
        finally
        {
            if (sent > 0)
            {
                var elapsed = (sent - 1) * interval + release;
                frame[0] = Contact(0, Up, xs[sent - 1], ys[sent - 1]);
                frame[0].pointer.performanceCount = (ulong)WaitForSample(start, elapsed);
                Check(InjectTouchInput(1, frame), "Timed touch up");
            }
        }
    }

    static long WaitForSample(long start, int offset)
    {
        var stamp = start + Stopwatch.Frequency * offset / 1000;
        var remaining = (stamp - Stopwatch.GetTimestamp()) * 1000 / Stopwatch.Frequency;
        if (remaining > 4) Thread.Sleep((int)(remaining - 3));
        while (Stopwatch.GetTimestamp() < stamp) Thread.SpinWait(12);
        return stamp;
    }

    static TouchInfo Contact(uint id, uint flags, int x, int y)
    {
        return new TouchInfo
        {
            pointer = new PointerInfo
            {
                type = Touch, id = id, flags = flags,
                pixel = new Point { x = x, y = y }
            },
            mask = ContactArea,
            contact = new Rect { left = x - 2, top = y - 2, right = x + 2, bottom = y + 2 }
        };
    }

    static void Gesture(int[] xs, int[] ys, int delay, int hold, int secondContactStep, Action beforeRelease)
    {
        bool overlap = secondContactStep > 0;
        var contacts = new TouchInfo[overlap ? 2 : 1];
        uint active = 0;
        try
        {
            for (int i = 0; i < xs.Length + hold; i++)
            {
                int point = Math.Min(i, xs.Length - 1);
                int x = xs[point], y = ys[point];
                uint flags = InRange | InContact;
                contacts[0] = Contact(0, flags | (i == 0 ? Down : Update), x, y);
                uint count = 1;
                if (overlap && i >= secondContactStep)
                {
                    contacts[1] = Contact(1, flags | (i == secondContactStep ? Down : Update), x, y + 16);
                    count = 2;
                }
                Check(InjectTouchInput(count, contacts), i == 0 ? "Touch down" : "Touch move");
                active = count;
                Thread.Sleep(delay);
            }
            if (beforeRelease != null) beforeRelease();
        }
        finally
        {
            for (int i = 0; i < active; i++)
                contacts[i].pointer.flags = Up;
            if (active > 0) Check(InjectTouchInput(active, contacts), "Touch up");
        }
    }
}
