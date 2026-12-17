# Glow

## Требования
- Rust (stable) и Cargo
- Для проверки с эмулятором устройства (только Linux):
  - `socat`
  - Python 3 и `pyserial` (`pip install pyserial`)

## Сборка и запуск

```bash
cargo run -- path/to/program.glow # режим демо
cargo run -- path/to/program.glow --device path/to/device # режим с устройством
```

Пример:

```bash
cargo run -- examples/minimal.glow
cargo run -- examples/minimal.glow --device /dev/pts/3
```

## Тесты
```bash
cargo test
```


### Проверка с эмулятором

Нужно три терминала. Терминалы с `socat` и симулятором закрывать нельзя.

```bash
# Терминал 1: виртуальная пара портов
socat -d -d PTY,raw,echo=0 PTY,raw,echo=0
# вывод: PTY is /dev/pts/12 и PTY is /dev/pts/13

# Терминал 2: эмулятор на первом порту
python simulator.py /dev/pts/12

# Терминал 3: интерпретатор на втором порту
cargo run -- examples/rainbow.glow --device /dev/pts/13
```