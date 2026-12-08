using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Text;
using System.Threading.Tasks;
using System.Windows.Forms;

internal static class Launcher
{
    internal static readonly string[] Groups = {
        "geometry", "textures", "shadows", "effects", "water", "shadow-extra", "cheap-volumetrics"
    };
    internal static readonly string[] Labels = {
        "Menos detalhes de objetos, carros e vegetação", "Texturas e streaming leves",
        "Sombras básicas", "Menos efeitos e partículas", "Água e reflexos leves",
        "Sombras extras no mínimo", "Neblina, iluminação e lens flare leves"
    };

    [STAThread]
    private static int Main(string[] args)
    {
        if (args.Length == 1 && args[0] == "--self-test") return SelfTest();
        if (args.Length == 1 && args[0] == "--self-test-wait") {
            System.Threading.Thread.Sleep(15000);
            return 0;
        }
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Application.Run(new LauncherWindow(AppDomain.CurrentDomain.BaseDirectory));
        return 0;
    }

    internal static ProcessStartInfo Build(string engine, string game, string output, bool half,
                                          bool adaptive, bool compactHud, IEnumerable<string> selected, bool preload, bool probe,
                                          bool stockThreads = false, bool textureCache = false, bool copyMemo = false, bool reuseRt = false,
                                          bool stagedMenu = false, bool hddBatch = true, bool avoidHistory = false,
                                          bool rtMin = false, bool lowPost = false, bool singleQueue = false, bool readOnlyPso = false, bool shadowMiss = false)
    {
        if (output != "360p" && output != "540p" && output != "720p")
            throw new ArgumentException("Resolução inválida.");
        if (half && output != "360p" && output != "720p") throw new ArgumentException("A escala de 50% exige saída em 360p ou 720p.");
        if (half && output == "720p" && compactHud) throw new ArgumentException("Use a interface padrão com a cena em 360p e saída em 720p.");
        var start = new ProcessStartInfo(engine) {
            UseShellExecute = false,
            WorkingDirectory = Path.GetDirectoryName(engine),
            Arguments = probe ? "warp-info" : "run " + QuoteExecutable(game) + " --console series-s --execute",
            CreateNoWindow = true,
            RedirectStandardOutput = true,
            RedirectStandardError = true
        };
        var env = start.EnvironmentVariables;
        foreach (string k in new[] { "LARP_NATIVE_OUTPUT", "LARP_NATIVE_SIZE", "LARP_EXPERIMENTAL_VIRTUAL_HUD",
            "LARP_ALLOW_NO_RT", "LARP_FG_BACKEND", "LARP_PRELOAD", "LARP_AGILITY",
            "LARP_WARP_HUD_720" }) env.Remove(k);
        env["LARP_WARP"] = "1";
        if (probe) return start;
        env["LARP_RESOLUTION"] = output;
        env["LARP_WARP_HUD_720"] = compactHud ? "1" : "0";
        env["LARP_FRAME_GENERATION"] = "off";
        env["LARP_UPSCALER"] = "off";
        env["LARP_MFG_UNLOCKER"] = "0";
        env["LARP_D3D12_DEBUG"] = "0";
        env["LARP_D3D12_GBV"] = "0";
        env["LARP_SKIP_INTRO"] = "1";
        env["LARP_PIPELINE_BLOBS"] = "1";
        env["LARP_KEEP_GRAPHICS_PIPELINES"] = "0";
        env["LARP_KEEP_DRAWN_PIPELINES"] = "0";
        env["LARP_PRELOAD_THREADS"] = "1";
        env["LARP_WARP_STAGED_MENU"] = stagedMenu && !preload ? "1" : "0";
        env["LARP_WARP_HDD_BATCH"] = hddBatch ? "1" : "0";
        env["LARP_WARP_PIPELINE_READ_ONLY"] = readOnlyPso && !preload ? "1" : "0";
        env["LARP_WARP_SHADOW_MISS"] = shadowMiss ? "1" : "0";
        env["LARP_WARP_NO_HISTORY_WARMUP"] = avoidHistory && !preload ? "1" : "0";
        if (stockThreads) env["LARP_SUBRENDER_WORKERS"] = "5";
        else env.Remove("LARP_SUBRENDER_WORKERS");
        env["LARP_TEXTURE_AT_CACHE"] = textureCache ? "1" : "0";
        env["LARP_COPY_MEMO"] = copyMemo ? "1" : "0";
        env["LARP_WARP_RT_SCRATCH_REUSE"] = reuseRt ? "1" : "0";
        env["LARP_DSTORAGE_WORKERS"] = "1";
        env["LARP_WARP_ADAPTIVE_RAM"] = adaptive ? "1" : "0";
        if (adaptive) {
            env.Remove("LARP_DSTORAGE_STAGING_MB");
            env.Remove("DARNER_DSTORAGE_STAGING_MB");
            env["LARP_PIPELINE_BLOBS_MEMORY_MB"] = "16";
        }
        var choices = new HashSet<string>(selected, StringComparer.Ordinal);
        var approved = new List<string>();
        foreach (string g in Groups) if (choices.Contains(g)) approved.Add(g);
        if (half) approved.Add("render-half");
        if (rtMin) approved.Add("rt-min");
        if (lowPost) approved.Add("ultra-low-post");
        if (singleQueue) approved.Add("single-queue");
        env["LARP_LEGACY_GRAPHICS"] = string.Join(",", approved.ToArray());
        env["LARP_TEXTURE_DETAIL"] = choices.Contains("textures") ? "2" : "0";
        if (choices.Contains("textures")) env["LARP_KEPT_MIPS_MB"] = "32";
        if (preload) env["LARP_PRELOAD"] = "1";
        return start;
    }

    // Only receives the already-open Process for the launcher's own child,
    // never a PID or a program name supplied by the user.
    internal static void ForceStop(Process child)
    {
        try { if (!child.HasExited) child.Kill(); }
        catch (InvalidOperationException) {
            if (!child.HasExited) throw;
        }
    }

    private static string QuoteExecutable(string path)
    {
        // A Windows .exe path cannot contain a literal quote or end in a backslash.
        if (string.IsNullOrWhiteSpace(path) || path.IndexOfAny(new[] {'"', '\r', '\n', '\0'}) >= 0 ||
            !path.EndsWith(".exe", StringComparison.OrdinalIgnoreCase))
            throw new ArgumentException("Selecione um arquivo .exe válido.");
        return "\"" + path + "\"";
    }

    private static int SelfTest()
    {
        const string engine = @"C:\Larp WARP\larp.exe";
        const string game = @"C:\Meu Jogo\game.exe";
        Environment.SetEnvironmentVariable("LARP_ALLOW_NO_RT", "1");
        Environment.SetEnvironmentVariable("LARP_NATIVE_OUTPUT", "4k");
        Environment.SetEnvironmentVariable("LARP_PRELOAD", "1");
        var a = Build(engine, game, "360p", true, true, true, new[] {"water", "bad", "geometry"}, false, false);
        var b = Build(engine, game, "360p", true, true, true, new[] {"water", "bad", "geometry"}, true, false);
        if (a.Arguments != "run \"" + game + "\" --console series-s --execute" || a.FileName != engine ||
            a.EnvironmentVariables["LARP_LEGACY_GRAPHICS"] != "geometry,water,render-half" ||
            a.EnvironmentVariables["LARP_ALLOW_NO_RT"] != null ||
            a.EnvironmentVariables["LARP_NATIVE_OUTPUT"] != null ||
            a.EnvironmentVariables["LARP_PRELOAD"] != null || b.EnvironmentVariables["LARP_PRELOAD"] != "1" ||
            a.EnvironmentVariables["LARP_WARP_ADAPTIVE_RAM"] != "1" ||
            a.EnvironmentVariables["LARP_WARP_HUD_720"] != "1") return 1;
        foreach (string key in b.EnvironmentVariables.Keys)
            if (key != "LARP_PRELOAD" && b.EnvironmentVariables[key] != a.EnvironmentVariables[key]) return 2;
        try { Build(engine, game, "540p", true, true, true, Groups, false, false); return 3; }
        catch (ArgumentException) { }
        if (Build(engine, null, "720p", false, false, false, Groups, false, true).Arguments != "warp-info") return 4;
        var scaled = Build(engine, game, "720p", true, true, false, new[] {"water"}, false, false);
        if (scaled.EnvironmentVariables["LARP_RESOLUTION"] != "720p" ||
            scaled.EnvironmentVariables["LARP_LEGACY_GRAPHICS"] != "water,render-half" ||
            scaled.EnvironmentVariables["LARP_WARP_HUD_720"] != "0") return 7;
        try { Build(engine, game, "720p", true, true, true, Groups, false, false); return 8; }
        catch (ArgumentException) { }
        var tuned = Build(engine, game, "720p", false, true, false, Groups, false, false, true, true, false, true);
        if (tuned.EnvironmentVariables["LARP_SUBRENDER_WORKERS"] != "5" ||
            tuned.EnvironmentVariables["LARP_TEXTURE_AT_CACHE"] != "1" ||
            tuned.EnvironmentVariables["LARP_COPY_MEMO"] != "0" ||
            tuned.EnvironmentVariables["LARP_WARP_RT_SCRATCH_REUSE"] != "1" ||
            scaled.EnvironmentVariables["LARP_SUBRENDER_WORKERS"] != null ||
            scaled.EnvironmentVariables["LARP_TEXTURE_AT_CACHE"] != "0" ||
            scaled.EnvironmentVariables["LARP_WARP_RT_SCRATCH_REUSE"] != "0") return 9;
        var copies = Build(engine, game, "720p", false, true, false, Groups, false, false, copyMemo: true);
        if (copies.EnvironmentVariables["LARP_COPY_MEMO"] != "1" ||
            copies.EnvironmentVariables["LARP_TEXTURE_AT_CACHE"] != "0") return 10;
        var staged = Build(engine, game, "720p", false, true, false, Groups, false, false, stagedMenu: true);
        var fullWarm = Build(engine, game, "720p", false, true, false, Groups, true, false, stagedMenu: true, hddBatch: false);
        if (staged.EnvironmentVariables["LARP_WARP_STAGED_MENU"] != "1" ||
            staged.EnvironmentVariables["LARP_WARP_HDD_BATCH"] != "1" ||
            fullWarm.EnvironmentVariables["LARP_WARP_STAGED_MENU"] != "0" ||
            fullWarm.EnvironmentVariables["LARP_WARP_HDD_BATCH"] != "0") return 11;
        var lean = Build(engine, game, "720p", false, true, false, Groups, false, false, avoidHistory: true);
        var warmLean = Build(engine, game, "720p", false, true, false, Groups, true, false, avoidHistory: true);
        if (lean.EnvironmentVariables["LARP_WARP_NO_HISTORY_WARMUP"] != "1" ||
            warmLean.EnvironmentVariables["LARP_WARP_NO_HISTORY_WARMUP"] != "0") return 12;
        Environment.SetEnvironmentVariable("LARP_ALLOW_NO_RT", "1");
        var rt = Build(engine, game, "720p", false, true, false, new string[0], false, false, rtMin: true);
        var post = Build(engine, game, "720p", false, true, false, new string[0], false, false, lowPost: true);
        var queues = Build(engine, game, "720p", false, true, false, new string[0], false, false, singleQueue: true);
        Environment.SetEnvironmentVariable("LARP_ALLOW_NO_RT", null);
        if (rt.EnvironmentVariables["LARP_LEGACY_GRAPHICS"] != "rt-min" ||
            rt.EnvironmentVariables["LARP_RESOLUTION"] != "720p" ||
            rt.EnvironmentVariables["LARP_ALLOW_NO_RT"] != null ||
            post.EnvironmentVariables["LARP_LEGACY_GRAPHICS"] != "ultra-low-post" ||
            queues.EnvironmentVariables["LARP_LEGACY_GRAPHICS"] != "single-queue") return 13;
        var readOnly = Build(engine, game, "720p", false, true, false, Groups, false, false, readOnlyPso: true);
        var warmWrites = Build(engine, game, "720p", false, true, false, Groups, true, false, readOnlyPso: true);
        if (readOnly.EnvironmentVariables["LARP_WARP_PIPELINE_READ_ONLY"] != "1" ||
            readOnly.EnvironmentVariables["LARP_PIPELINE_BLOBS"] != "1" ||
            warmWrites.EnvironmentVariables["LARP_WARP_PIPELINE_READ_ONLY"] != "0") return 14;
        var pilot = Build(engine, game, "720p", false, true, false, Groups, false, false, shadowMiss: true);
        if (pilot.EnvironmentVariables["LARP_WARP_SHADOW_MISS"] != "1" ||
            readOnly.EnvironmentVariables["LARP_WARP_SHADOW_MISS"] != "0" ||
            pilot.EnvironmentVariables["LARP_RESOLUTION"] != "720p") return 15;
        using (var test = Process.Start(new ProcessStartInfo(Application.ExecutablePath, "--self-test-wait") {
            UseShellExecute = false, CreateNoWindow = true
        })) {
            if (test == null) return 5;
            ForceStop(test);
            if (!test.WaitForExit(5000) || test.ExitCode == 0) return 6;
        }
        return 0;
    }
}

internal sealed class LauncherWindow : Form
{
    private readonly string engine;
    private readonly TextBox game = new TextBox();
    private readonly ComboBox output = new ComboBox();
    private readonly CheckBox half = new CheckBox();
    private readonly CheckBox adaptive = new CheckBox();
    private readonly CheckBox compact = new CheckBox();
    private readonly CheckBox stockThreads = new CheckBox();
    private readonly CheckBox textureCache = new CheckBox();
    private readonly CheckBox copyMemo = new CheckBox();
    private readonly CheckBox reuseRt = new CheckBox();
    private readonly CheckBox stagedMenu = new CheckBox();
    private readonly CheckBox hddBatch = new CheckBox();
    private readonly CheckBox avoidHistory = new CheckBox();
    private readonly CheckBox rtMin = new CheckBox();
    private readonly CheckBox lowPost = new CheckBox();
    private readonly CheckBox singleQueue = new CheckBox();
    private readonly CheckBox readOnlyPso = new CheckBox();
    private readonly CheckBox shadowMiss = new CheckBox();
    private readonly CheckedListBox groups = new CheckedListBox();
    private readonly Button play = new Button();
    private readonly Button warm = new Button();
    private readonly Button probe = new Button();
    private readonly Button stop = new Button();
    private readonly TextBox log = new TextBox();
    private readonly Label status = new Label();
    private readonly object logLock = new object();
    private readonly Queue<string> pending = new Queue<string>();
    private bool busy;
    private bool stopRequested;
    private Process active;
    private readonly System.Windows.Forms.Timer flush = new System.Windows.Forms.Timer { Interval = 200 };

    internal LauncherWindow(string folder)
    {
        engine = Path.Combine(folder, "larp.exe");
        Text = "LARP WARP | Legacy";
        Font = new Font("Segoe UI", 9F);
        AutoScaleMode = AutoScaleMode.Font;
        StartPosition = FormStartPosition.CenterScreen;
        MinimumSize = new Size(560, 445);
        ClientSize = new Size(660, 595);
        BackColor = Color.FromArgb(19, 23, 32);
        ForeColor = Color.FromArgb(232, 235, 240);
        var scroll = new Panel { Dock = DockStyle.Fill, AutoScroll = true };
        Controls.Add(scroll);
        var stack = new TableLayoutPanel {
            Dock = DockStyle.Top, AutoSize = true, AutoSizeMode = AutoSizeMode.GrowAndShrink,
            Padding = new Padding(20, 14, 20, 14), ColumnCount = 1
        };
        stack.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100));
        scroll.Controls.Add(stack);
        var heading = new Label {
            Text = "LARP WARP  /  LEGACY", AutoSize = true, Font = new Font("Segoe UI Semibold", 19F),
            Margin = new Padding(3, 3, 3, 5)
        };
        stack.Controls.Add(heading);
        stack.Controls.Add(LabelOf("Renderização por CPU • Ajustes experimentais para PCs com pouca memória."));
        stack.Controls.Add(LabelOf("Executável do jogo"));
        var picker = new TableLayoutPanel { ColumnCount = 2, Dock = DockStyle.Fill, AutoSize = true };
        picker.ColumnStyles.Add(new ColumnStyle(SizeType.Percent, 100));
        picker.ColumnStyles.Add(new ColumnStyle(SizeType.AutoSize));
        game.Dock = DockStyle.Fill;
        picker.Controls.Add(game, 0, 0);
        var choose = new Button { Text = "Procurar…", AutoSize = true };
        choose.Click += delegate {
            using (var dialog = new OpenFileDialog { Filter = "Executáveis (*.exe)|*.exe", CheckFileExists = true }) {
                if (dialog.ShowDialog(this) == DialogResult.OK) game.Text = dialog.FileName;
            }
        };
        picker.Controls.Add(choose, 1, 0);
        stack.Controls.Add(picker);
        var options = new FlowLayoutPanel { AutoSize = true, Dock = DockStyle.Fill, WrapContents = true };
        options.Controls.Add(LabelOf("Saída"));
        output.DropDownStyle = ComboBoxStyle.DropDownList;
        output.Items.AddRange(new object[] {"360p", "540p", "720p"});
        output.SelectedIndex = 2;
        output.Width = 80;
        options.Controls.Add(output);
        half.AutoSize = true; half.Checked = false;
        adaptive.Text = "RAM adaptativa"; adaptive.AutoSize = true; adaptive.Checked = true;
        options.Controls.Add(half);
        options.Controls.Add(adaptive);
        compact.Text = "Interface leve 720p (experimental)"; compact.AutoSize = true; compact.Checked = false;
        options.Controls.Add(compact);
        EventHandler updateScene = delegate {
            bool at720 = output.SelectedIndex == 2;
            half.Text = at720 ? "Cena 3D em ~360p (experimental)" : "Cena 3D em ~180p (experimental)";
            half.Enabled = output.SelectedIndex != 1 && (!at720 || !compact.Checked);
            if (!half.Enabled) half.Checked = false;
            compact.Enabled = !at720 || !half.Checked;
        };
        output.SelectedIndexChanged += updateScene;
        compact.CheckedChanged += updateScene;
        half.CheckedChanged += updateScene;
        updateScene(this, EventArgs.Empty);
        stack.Controls.Add(options);
        stack.Controls.Add(LabelOf("Ajustes gráficos"));
        groups.Dock = DockStyle.Fill; groups.Height = 130; groups.IntegralHeight = false;
        groups.CheckOnClick = true;
        groups.BackColor = Color.FromArgb(28, 33, 45); groups.ForeColor = ForeColor;
        foreach (string label in Launcher.Labels) groups.Items.Add(label, true);
        stack.Controls.Add(groups);
        stack.Controls.Add(LabelOf("Desempenho experimental (teste um ajuste por vez)"));
        var performance = new FlowLayoutPanel { AutoSize = true, Dock = DockStyle.Fill, WrapContents = true };
        stockThreads.Text = "5 threads de render";
        textureCache.Text = "Cache de buscas de texturas";
        copyMemo.Text = "Cache de buscas de cópias";
        reuseRt.Text = "Reutilizar memória temporária do DXR";
        foreach (CheckBox option in new[] {stockThreads, textureCache, copyMemo, reuseRt}) {
            option.AutoSize = true;
            performance.Controls.Add(option);
        }
        stack.Controls.Add(performance);
        var loading = new FlowLayoutPanel { AutoSize = true, Dock = DockStyle.Fill, WrapContents = true };
        stagedMenu.Text = "Menu em etapas (experimental)";
        hddBatch.Text = "Agrupar escritas no HD";
        hddBatch.Checked = true;
        avoidHistory.Text = "Poupar RAM: nao reaquecer historico";
        readOnlyPso.Text = "Usar cache de pipelines sem gravar (HD)";
        foreach (CheckBox option in new[] {stagedMenu, hddBatch, avoidHistory, readOnlyPso}) {
            option.AutoSize = true;
            loading.Controls.Add(option);
        }
        stack.Controls.Add(loading);
        var ultra = new FlowLayoutPanel { AutoSize = true, Dock = DockStyle.Fill, WrapContents = true };
        rtMin.Text = "Sombras RT no mínimo";
        lowPost.Text = "Efeitos ultra-leves (sem TAA)";
        singleQueue.Text = "Desligar filas extras do jogo";
        shadowMiss.Text = "Teste: um passe de sombra sem raios";
        foreach (CheckBox option in new[] {rtMin, lowPost, singleQueue, shadowMiss}) {
            option.AutoSize = true;
            ultra.Controls.Add(option);
        }
        stack.Controls.Add(ultra);
        stack.Controls.Add(LabelOf("Ajustes experimentais separados. DXR continua obrigatório."));
        var row = new FlowLayoutPanel { AutoSize = true, Dock = DockStyle.Fill, WrapContents = true };
        foreach (Button b in new[] {play, warm, probe, stop}) { b.AutoSize = true; b.MinimumSize = new Size(96, 30); row.Controls.Add(b); }
        play.Text = "Jogar"; warm.Text = "Preparar shaders"; probe.Text = "Verificar WARP";
        stop.Text = "Parar"; stop.Enabled = false;
        stop.Click += async delegate { await Stop(); };
        play.Click += async delegate { await Run(false, false); };
        warm.Click += async delegate { await Run(true, false); };
        probe.Click += async delegate { await Run(false, true); };
        stack.Controls.Add(row);
        status.AutoSize = true;
        status.Text = "Preparar shaders usa o histórico de partidas anteriores; não abre o gameplay.";
        stack.Controls.Add(status);
        log.Dock = DockStyle.Fill; log.Height = 100;
        log.Multiline = true; log.ReadOnly = true; log.ScrollBars = ScrollBars.Vertical;
        log.BackColor = Color.FromArgb(12, 15, 22); log.ForeColor = ForeColor;
        stack.Controls.Add(log);
        flush.Tick += delegate { Drain(); };
        flush.Start();
        FormClosing += delegate(object sender, FormClosingEventArgs e) {
            if (busy) { e.Cancel = true; status.Text = "Feche o jogo normalmente ou clique em Parar."; }
        };
    }

    private static Label LabelOf(string text) { return new Label { Text = text, AutoSize = true, Margin = new Padding(3, 5, 3, 5) }; }

    private void Record(string line)
    {
        if (line == null) return;
        lock (logLock) {
            if (pending.Count == 160) pending.Dequeue();
            pending.Enqueue(line.Length > 1200 ? line.Substring(0, 1200) : line);
        }
    }

    private void Drain()
    {
        var text = new StringBuilder();
        lock (logLock) while (pending.Count != 0) text.AppendLine(pending.Dequeue());
        if (text.Length > 0) {
            if (log.TextLength > 14000) log.Text = log.Text.Substring(log.TextLength - 6000);
            log.AppendText(text.ToString());
        }
    }

    private async Task Stop()
    {
        var child = active;
        if (child == null || !stop.Enabled) return;
        stop.Enabled = false;
        try {
            if (child.HasExited) return;
            if (child.CloseMainWindow()) {
                stopRequested = true;
                status.Text = "Pedindo ao jogo para fechar…";
                await Task.Delay(2500);
                if (!ReferenceEquals(active, child) || child.HasExited) return;
            }
            var answer = MessageBox.Show(this,
                "O LARP ainda está aberto. Forçar o fechamento pode perder progresso não salvo.",
                "Forçar fechamento?", MessageBoxButtons.YesNo, MessageBoxIcon.Warning,
                MessageBoxDefaultButton.Button2);
            if (answer == DialogResult.Yes && ReferenceEquals(active, child)) {
                Launcher.ForceStop(child);
                stopRequested = true;
                status.Text = "Encerrando o LARP…";
            }
        } catch (Exception e) {
            if (ReferenceEquals(active, child)) status.Text = "Não foi possível parar: " + e.Message;
        } finally { if (ReferenceEquals(active, child)) stop.Enabled = true; }
    }

    private async Task Run(bool preload, bool check)
    {
        if (busy) return;
        try {
            if (!File.Exists(engine)) throw new FileNotFoundException("Coloque o launcher na mesma pasta que o larp.exe do pacote WARP.");
            string path = game.Text.Trim().Trim('"');
            if (!check) {
                if (path.Length == 0) throw new ArgumentException("Selecione o executável do jogo.");
                path = Path.GetFullPath(path);
                if (!File.Exists(path) || string.Equals(path, engine, StringComparison.OrdinalIgnoreCase) ||
                    string.Equals(path, Application.ExecutablePath, StringComparison.OrdinalIgnoreCase))
                    throw new ArgumentException("Selecione o .exe do jogo, não o launcher ou larp.exe.");
            }
            var selected = new List<string>();
            foreach (int i in groups.CheckedIndices) selected.Add(Launcher.Groups[i]);
            var info = Launcher.Build(engine, path, (string)output.SelectedItem,
                half.Enabled && half.Checked, adaptive.Checked, compact.Checked, selected, preload, check,
                stockThreads.Checked, textureCache.Checked, copyMemo.Checked, reuseRt.Checked, stagedMenu.Checked, hddBatch.Checked, avoidHistory.Checked,
                rtMin.Checked, lowPost.Checked, singleQueue.Checked, readOnlyPso.Checked, shadowMiss.Checked);
            busy = true; stopRequested = false; play.Enabled = warm.Enabled = probe.Enabled = false;
            log.Clear();
            status.Text = check ? "Verificando dispositivo WARP…" : preload ? "Preparando shaders conhecidos…" : "LARP em execução…";
            int code;
            using (var proc = new Process { StartInfo = info }) {
                proc.OutputDataReceived += delegate(object sender, DataReceivedEventArgs e) { Record(e.Data); };
                proc.ErrorDataReceived += delegate(object sender, DataReceivedEventArgs e) { Record(e.Data); };
                if (!proc.Start()) throw new InvalidOperationException("Não foi possível iniciar o LARP.");
                active = proc; stop.Enabled = true;
                try {
                    proc.BeginOutputReadLine(); proc.BeginErrorReadLine();
                    code = await Task.Run(delegate { proc.WaitForExit(); return proc.ExitCode; });
                } finally { active = null; stop.Enabled = false; }
            }
            Drain();
            status.Text = stopRequested ? "Processo encerrado pelo launcher. Confira o log abaixo." : code != 0 ? "O LARP saiu com código " + code + ". Veja o log abaixo." :
                check ? "Verificação de dispositivo concluída. Isso não confirma gameplay." :
                preload ? "Processo encerrado. Veja no log se havia shaders conhecidos para preparar." : "Jogo encerrado.";
        } catch (Exception e) { status.Text = e.Message; }
        finally { busy = false; play.Enabled = warm.Enabled = probe.Enabled = true; }
    }

    protected override void Dispose(bool disposing)
    {
        if (disposing) flush.Dispose();
        base.Dispose(disposing);
    }
}
