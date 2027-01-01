# Kitsara

**Idiomas:** [English](README.md) · [Português (Brasil)](README.pt-BR.md) · **Español** · [Français](README.fr.md) · [Deutsch](README.de.md) · [简体中文](README.zh-CN.md) · [日本語](README.ja.md) · [한국어](README.ko.md)

Kitsara muestra la temperatura del ordenador en la barra de menús o en la bandeja del sistema. Funciona en macOS (Apple Silicon) y Linux, y muestra los sensores, ventiladores, potencia, presión de memoria y procesos detrás de la lectura. Versión **0.1.0**, escrito en el lenguaje Blood. La app tiene licencia MIT y no tiene clave de licencia, paywall ni modo lite.

## Beneficios

- La temperatura actual permanece visible en la barra de menús o en la bandeja, coloreada según el estado, para consultarla sin abrir la ventana.
- La ventana muestra qué está produciendo el calor: temperatura por núcleo, potencia por dominio, ventiladores, batería, presión de memoria y procesos ordenados por CPU o memoria.
- La limpieza de Storage mueve elementos a la Papelera y registra un log de auditoría, para que puedas rastrear lo que se eliminó. La limpieza automática semanal es opcional y está desactivada por defecto.
- Los sensores ausentes quedan vacíos en lugar de mostrar un número inventado. La app solo observa y nunca cambia la frecuencia, el voltaje ni la velocidad de los ventiladores.
- Todas las funciones están disponibles sin pagar, y el código es abierto con licencia MIT.

## Qué hace

- Muestra la temperatura en la barra de menús o en la bandeja, coloreada según el estado: normal, atención, caliente, crítico. El icono del zorro y su animación siguen la temperatura.
- Overview con temperatura general, CPU, GPU, memoria y consumo de energía; panel de energía con relojes, ventiladores, batería y presión de memoria.
- Historial de tres minutos y temperatura por núcleo: eficiencia, rendimiento y Super Cores en macOS.
- Procesos ordenados por CPU, memoria o nombre; sensores con búsqueda y filtro por grupo.
- Consumo de energía por dominio y frecuencias de los clústeres.
- Aviso nativo cuando la temperatura se vuelve crítica, con cinco minutos de silencio entre avisos.
- Storage mueve los elementos seleccionados a la Papelera, escribe un log de auditoría en `cleanup-log.jsonl` con las últimas 500 entradas y ofrece limpieza automática semanal opcional, desactivada por defecto. El helper opcional de IA local `kitsara-ai` recibe solo metadatos de los elementos y sugiere explicaciones y prioridades; nunca cambia el riesgo, la selección ni las rutas. Sin el helper, las reglas integradas hacen el trabajo.
- Ajustes de apariencia, colores térmicos, animaciones, diseño de Overview, barra de menús y insignia de colaborador.
- En Linux, los sensores vienen de `hwmon`, `thermal_zone`, `powercap`/RAPL, `/proc` y `/sys`.

## Por qué existe

Kitsara nació en diciembre de 2026 como una app de barra de menús para macOS en Apple Silicon. Se creó para un caso sencillo: el equipo se calienta durante el trabajo pesado y quieres ver la temperatura de un vistazo y descubrir qué está usando la CPU. La barra de menús muestra el estado térmico actual, y la ventana muestra los sensores, la potencia y los procesos detrás de él.

El 26/12/2026 la app se reescribió en Blood y se publicó como código abierto bajo MIT, con una versión para Linux. La app anterior en Tauri 2 requería una licencia y tenía modo lite; ambos se eliminaron en la reescritura, como registra el [ADR 0002](docs/adr/0002-sem-licenca-contribuicao-voluntaria.md). La separación entre la app pública y el sitio privado está en el [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md).

## Nombre

Kitsara lleva el nombre del zorro fénec. Sus orejas grandes funcionan como radiadores de calor, lo que encaja con el enfoque de la app en la temperatura. El zorro es el icono predeterminado de la barra de menús, y su animación cambia según el estado térmico.

## Descarga y requisitos

La [release 0.1.0](https://github.com/claudiumio/kitsara/releases/tag/v0.1.0) publica el paquete Linux amd64 `kitsara_0.1.0_amd64.deb` y sus sumas de verificación en `SHA256SUMS`. Necesita Linux amd64 en Ubuntu 24.04+ o Debian 13+ (glibc 2.38 o posterior), una pantalla X11 y un controlador Vulkan. Esta release no incluye un binario macOS firmado; en macOS, compila desde el código con los pasos de abajo. En Linux también puedes compilar desde el código o generar el paquete `.deb` localmente.

```bash
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/kitsara_0.1.0_amd64.deb
curl -LO https://github.com/claudiumio/kitsara/releases/download/v0.1.0/SHA256SUMS
sha256sum -c SHA256SUMS
sudo apt install ./kitsara_0.1.0_amd64.deb
```

Para compilar desde el código, los requisitos son:

- **Blood 0.0.20** en el `PATH` (`~/.blood/bin`)
- **Clang**. En Linux, usa el wrapper de Clang del repositorio mediante `BLOOD_CC`; el paquete `ui` 0.0.20 fijado necesita Clang 19 o posterior.
- **macOS en Apple Silicon** o **Linux** con pantalla X11 y `curl`. En un servidor sin pantalla, ejecuta con Xvfb.

```bash
curl -fsSL https://blood-lang.org/install.sh -o /tmp/install-blood.sh
sh /tmp/install-blood.sh --version 0.0.20
export PATH="$HOME/.blood/bin:$PATH"
```

## Compilar, probar y ejecutar

```bash
cd blood
blood pkg fetch                              # descarga las dependencias fijadas en package.lock
blood check
blood test
export BLOOD_CC="$PWD/scripts/blood-cc.sh"   # Linux
blood build kitsara.main -o /tmp/kitsara-ui
KITSARA_SHOW=1 /tmp/kitsara-ui               # en Linux la ventana se abre por defecto
```

En macOS sin `KITSARA_SHOW`, la app arranca solo con el elemento de la barra de menús: clic izquierdo abre y cierra la ventana, clic derecho abre "Open Kitsara" y "Quit Kitsara". En Linux la ventana se abre con el icono de la bandeja; cerrar la ventana la oculta y, si no hay bandeja disponible, la app se cierra.

### Paquete para Debian y Ubuntu

```bash
cd blood
sudo scripts/install_wgpu.sh    # wgpu-native fijado, instalado en /usr/local
scripts/package_deb.sh          # genera dist/kitsara_0.1.0_amd64.deb
sudo apt install ./dist/kitsara_0.1.0_amd64.deb
```

Generado en Ubuntu 24.04, el paquete requiere glibc 2.38 o posterior (Ubuntu 24.04+, Debian 13+).

El CI en `.github/workflows/blood.yml` también genera, instala y prueba este paquete. Ejecuta `blood pkg fetch`, `blood check` y `blood test` en Linux en cada pull request y en `main`.

## Estructura

- `blood/`: la app en Blood, con código (`.blood`), shims nativos (`platform/macos.m`, `platform/linux.c`, `platform/linux_tray.c`), el wrapper de Clang y las pruebas Blood.
- [`blood/README.md`](blood/README.md): módulos, plataformas, datos de configuración y lo que falta.
- [`GLOSSARY.md`](GLOSSARY.md): términos del dominio usados en el código y la documentación.
- [`docs/adr/`](docs/adr/): decisiones de arquitectura (app en Blood en el repositorio público, sitio en el privado; sin licencia, contribución voluntaria).

## Límites

- Cada chip expone sensores diferentes. Cuando un sensor no existe, la app lo muestra vacío en lugar de inventar un número.
- La lista de procesos muestra el top 40 por CPU y el top 15 por memoria, no el conjunto completo del sistema.
- La app solo observa. No cambia la frecuencia, el voltaje ni la velocidad de los ventiladores.
- Blood es pre-alpha: la biblioteca de criptografía/TLS y el runtime no están auditados. `blood/package.lock` está fijado en 0.0.20.
- Linux aún no tiene paquete para arm64, y macOS aún no tiene un bundle firmado ni notarizado. Detalles en [`blood/README.md`](blood/README.md).

## Licencia

Kitsara se distribuye bajo la [licencia MIT](LICENSE). Copyright (c) 2026 Claudio Rocha Júnior.

## Apoyo y contribución

Kitsara es gratuito y de código abierto bajo MIT. No hay clave de licencia, paywall ni modo lite, y todas las funciones están disponibles sin pagar.

**Contribuciones voluntarias.** Las contribuciones se gestionan en el sitio de Kitsara, que registra donaciones únicas o mensuales a través de Stripe. La app usa `https://kitsara.app` por defecto; define `KITSARA_SITE_URL` para apuntar a otro origen. Después de contribuir, abre Ajustes, introduce el mismo correo electrónico, pide un código de seis dígitos y confírmalo para obtener la insignia de colaborador. Las contribuciones no desbloquean funciones. El sitio y la integración de pago viven en un repositorio privado separado, como describe el [ADR 0001](docs/adr/0001-app-em-blood-no-repo-publico.md).

**Soporte pago.** Una pequeña oferta de soporte pago opcional está en consideración y todavía no está disponible. Hoy no existe un plan de soporte pago, precio, checkout ni nivel de soporte. La app sigue siendo gratuita y sin paywall.

**Código e issues.** Las issues y pull requests son bienvenidas en este repositorio. Ejecuta `blood check` y `blood test` antes de enviar un cambio. El CI en `.github/workflows/blood.yml` ejecuta `blood pkg fetch`, `blood check` y `blood test` en Linux en cada pull request y en `main`, y también genera, instala y prueba el paquete `.deb`.
