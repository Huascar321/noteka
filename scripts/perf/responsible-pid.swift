// Imprime "<pid> <pid responsable>" por argumento. Usa la SPI de libSystem que también
// usa el Monitor de Actividad para agrupar procesos XPC (WebKit) bajo su app; no requiere root.
// Si la SPI no existe, sale con código 2 y el arnés usa diferencia de conjuntos.
import Darwin

typealias Responsible = @convention(c) (pid_t) -> pid_t
guard let symbol = dlsym(dlopen(nil, RTLD_NOW), "responsibility_get_pid_responsible_for_pid") else {
    fputs("responsibility_get_pid_responsible_for_pid no disponible\n", stderr)
    exit(2)
}
let responsible = unsafeBitCast(symbol, to: Responsible.self)
for argument in CommandLine.arguments.dropFirst() {
    guard let pid = pid_t(argument) else { continue }
    print("\(pid) \(responsible(pid))")
}
