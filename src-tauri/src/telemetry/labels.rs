// Sensor display names keyed by SMC key and chip platform.
// Data derived from the community sensor list in dkorunic/iSMC (facts only, no code).

#[derive(Clone, Copy)]
pub struct SensorLabel {
    pub key: &'static str,
    pub platform: &'static str,
    pub desc: &'static str,
}

pub static SENSOR_LABELS: &[SensorLabel] = &[
    SensorLabel {
        key: "TaTp",
        platform: "A18",
        desc: "Ambient Top Proximity",
    },
    SensorLabel {
        key: "TBLp",
        platform: "A18",
        desc: "Backlight Proximity",
    },
    SensorLabel {
        key: "Te04",
        platform: "A18",
        desc: "CPU Efficiency Core 1",
    },
    SensorLabel {
        key: "Te05",
        platform: "A18",
        desc: "CPU Efficiency Core 1",
    },
    SensorLabel {
        key: "Te06",
        platform: "A18",
        desc: "CPU Efficiency Core 1",
    },
    SensorLabel {
        key: "Te0R",
        platform: "A18",
        desc: "CPU Efficiency Core 2",
    },
    SensorLabel {
        key: "Te0S",
        platform: "A18",
        desc: "CPU Efficiency Core 2",
    },
    SensorLabel {
        key: "Te0T",
        platform: "A18",
        desc: "CPU Efficiency Core 2",
    },
    SensorLabel {
        key: "Tex0",
        platform: "A18",
        desc: "CPU Efficiency Cluster 1 Die",
    },
    SensorLabel {
        key: "Tex1",
        platform: "A18",
        desc: "CPU Efficiency Cluster 1 Die",
    },
    SensorLabel {
        key: "Tex2",
        platform: "A18",
        desc: "CPU Efficiency Cluster 2 Die",
    },
    SensorLabel {
        key: "Tex3",
        platform: "A18",
        desc: "CPU Efficiency Cluster 2 Die",
    },
    SensorLabel {
        key: "Tg04",
        platform: "A18",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg05",
        platform: "A18",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg0C",
        platform: "A18",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0d",
        platform: "A18",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0D",
        platform: "A18",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0e",
        platform: "A18",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0K",
        platform: "A18",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0L",
        platform: "A18",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "TH0p",
        platform: "A18",
        desc: "Flash/SSD Proximity",
    },
    SensorLabel {
        key: "Tp00",
        platform: "A18",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp01",
        platform: "A18",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp02",
        platform: "A18",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp04",
        platform: "A18",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp05",
        platform: "A18",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp06",
        platform: "A18",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp08",
        platform: "A18",
        desc: "CPU Performance Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tp09",
        platform: "A18",
        desc: "CPU Performance Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tp0A",
        platform: "A18",
        desc: "CPU Performance Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "A18",
        desc: "CPU Performance Cluster Aggregate 2",
    },
    SensorLabel {
        key: "Tp0D",
        platform: "A18",
        desc: "CPU Performance Cluster Aggregate 2",
    },
    SensorLabel {
        key: "Tp0E",
        platform: "A18",
        desc: "CPU Performance Cluster Aggregate 2",
    },
    SensorLabel {
        key: "Tp0l",
        platform: "A18",
        desc: "CPU Efficiency Core 3",
    },
    SensorLabel {
        key: "Tp0m",
        platform: "A18",
        desc: "CPU Efficiency Core 3",
    },
    SensorLabel {
        key: "Tp0n",
        platform: "A18",
        desc: "CPU Efficiency Core 3",
    },
    SensorLabel {
        key: "Tp0o",
        platform: "A18",
        desc: "CPU Efficiency Core 4",
    },
    SensorLabel {
        key: "Tp0q",
        platform: "A18",
        desc: "CPU Efficiency Core 4",
    },
    SensorLabel {
        key: "Tp0t",
        platform: "A18",
        desc: "CPU Efficiency Core 4",
    },
    SensorLabel {
        key: "Tpx0",
        platform: "A18",
        desc: "CPU Performance Cluster Die 1",
    },
    SensorLabel {
        key: "Tpx1",
        platform: "A18",
        desc: "CPU Performance Cluster Die 1",
    },
    SensorLabel {
        key: "Tpx2",
        platform: "A18",
        desc: "CPU Performance Cluster Die 2",
    },
    SensorLabel {
        key: "Tpx3",
        platform: "A18",
        desc: "CPU Performance Cluster Die 2",
    },
    SensorLabel {
        key: "TQ0d",
        platform: "A18",
        desc: "ISP Sensor 1",
    },
    SensorLabel {
        key: "TQ0j",
        platform: "A18",
        desc: "ISP Sensor 2",
    },
    SensorLabel {
        key: "TR5p",
        platform: "A18",
        desc: "5 GHz Radio Proximity",
    },
    SensorLabel {
        key: "Ts00",
        platform: "A18",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts01",
        platform: "A18",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts02",
        platform: "A18",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts04",
        platform: "A18",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts05",
        platform: "A18",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts06",
        platform: "A18",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts08",
        platform: "A18",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts09",
        platform: "A18",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0A",
        platform: "A18",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0C",
        platform: "A18",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0D",
        platform: "A18",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0E",
        platform: "A18",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0G",
        platform: "A18",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0H",
        platform: "A18",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0I",
        platform: "A18",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0K",
        platform: "A18",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ts0L",
        platform: "A18",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ts0M",
        platform: "A18",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "TS0p",
        platform: "A18",
        desc: "SSD Proximity 1",
    },
    SensorLabel {
        key: "TS1p",
        platform: "A18",
        desc: "SSD Proximity 2",
    },
    SensorLabel {
        key: "Tsx0",
        platform: "A18",
        desc: "SSD Aggregate",
    },
    SensorLabel {
        key: "Tsx1",
        platform: "A18",
        desc: "SSD Aggregate",
    },
    SensorLabel {
        key: "TTSp",
        platform: "A18",
        desc: "Touch Sensor Proximity",
    },
    SensorLabel {
        key: "TUCp",
        platform: "A18",
        desc: "USB-C Proximity",
    },
    SensorLabel {
        key: "TW0p",
        platform: "A18",
        desc: "WiFi Proximity",
    },
    SensorLabel {
        key: "TaFL",
        platform: "Apple",
        desc: "Airflow Front Left",
    },
    SensorLabel {
        key: "TaFR",
        platform: "Apple",
        desc: "Airflow Front Right",
    },
    SensorLabel {
        key: "TaLP",
        platform: "Apple",
        desc: "Airflow Left",
    },
    SensorLabel {
        key: "TaLT",
        platform: "Apple",
        desc: "Thunderbolt Left Proximity",
    },
    SensorLabel {
        key: "TaLW",
        platform: "Apple",
        desc: "Airflow Left Wall",
    },
    SensorLabel {
        key: "TAOL",
        platform: "Apple",
        desc: "Ambient Outside Lid",
    },
    SensorLabel {
        key: "TaRF",
        platform: "Apple",
        desc: "Airflow Right",
    },
    SensorLabel {
        key: "TaRL",
        platform: "Apple",
        desc: "Airflow Rear Left",
    },
    SensorLabel {
        key: "TaRR",
        platform: "Apple",
        desc: "Airflow Rear Right",
    },
    SensorLabel {
        key: "TaRT",
        platform: "Apple",
        desc: "Thunderbolt Right Proximity",
    },
    SensorLabel {
        key: "TaRW",
        platform: "Apple",
        desc: "Airflow Right Wall",
    },
    SensorLabel {
        key: "TaTP",
        platform: "Apple",
        desc: "Ambient Top Proximity",
    },
    SensorLabel {
        key: "TCDX",
        platform: "Apple",
        desc: "SoC Die Max",
    },
    SensorLabel {
        key: "TCMb",
        platform: "Apple",
        desc: "CPU Virtual Die",
    },
    SensorLabel {
        key: "TCMz",
        platform: "Apple",
        desc: "CPU Die Max",
    },
    SensorLabel {
        key: "TDBP",
        platform: "Apple",
        desc: "Board Diode Battery Proximity",
    },
    SensorLabel {
        key: "TDCR",
        platform: "Apple",
        desc: "Board Diode Center Right",
    },
    SensorLabel {
        key: "TDEC",
        platform: "Apple",
        desc: "Board Diode Edge Center",
    },
    SensorLabel {
        key: "TDeL",
        platform: "Apple",
        desc: "Board Diode edge Left",
    },
    SensorLabel {
        key: "TDEL",
        platform: "Apple",
        desc: "Board Diode Edge Left",
    },
    SensorLabel {
        key: "TDeR",
        platform: "Apple",
        desc: "Board Diode edge Right",
    },
    SensorLabel {
        key: "TDER",
        platform: "Apple",
        desc: "Board Diode Edge Right",
    },
    SensorLabel {
        key: "TDTC",
        platform: "Apple",
        desc: "Board Diode Top Center",
    },
    SensorLabel {
        key: "TDTP",
        platform: "Apple",
        desc: "Board Diode Top Proximity",
    },
    SensorLabel {
        key: "TDVx",
        platform: "Apple",
        desc: "Board Diode Virtual",
    },
    SensorLabel {
        key: "Tf04",
        platform: "Apple",
        desc: "Fabric Block 0",
    },
    SensorLabel {
        key: "Tf05",
        platform: "Apple",
        desc: "Fabric Block 0 Min",
    },
    SensorLabel {
        key: "Tf06",
        platform: "Apple",
        desc: "Fabric Block 0 Max",
    },
    SensorLabel {
        key: "Tf08",
        platform: "Apple",
        desc: "Fabric Block 0 Probe 1",
    },
    SensorLabel {
        key: "Tf09",
        platform: "Apple",
        desc: "Fabric Block 0 Probe 2",
    },
    SensorLabel {
        key: "Tf0A",
        platform: "Apple",
        desc: "Fabric Block 0 Probe 3",
    },
    SensorLabel {
        key: "Tf0B",
        platform: "Apple",
        desc: "Fabric Block 0 Probe 4",
    },
    SensorLabel {
        key: "Tf0E",
        platform: "Apple",
        desc: "Fabric Block 0",
    },
    SensorLabel {
        key: "Tf14",
        platform: "Apple",
        desc: "Fabric Block 1",
    },
    SensorLabel {
        key: "Tf15",
        platform: "Apple",
        desc: "Fabric Block 1 Min",
    },
    SensorLabel {
        key: "Tf16",
        platform: "Apple",
        desc: "Fabric Block 1 Max",
    },
    SensorLabel {
        key: "Tf18",
        platform: "Apple",
        desc: "Fabric Block 1 Probe 1",
    },
    SensorLabel {
        key: "Tf19",
        platform: "Apple",
        desc: "Fabric Block 1 Probe 2",
    },
    SensorLabel {
        key: "Tf1A",
        platform: "Apple",
        desc: "Fabric Block 1 Probe 3",
    },
    SensorLabel {
        key: "Tf1B",
        platform: "Apple",
        desc: "Fabric Block 1 Probe 4",
    },
    SensorLabel {
        key: "Tf1E",
        platform: "Apple",
        desc: "Fabric Block 1",
    },
    SensorLabel {
        key: "Tf24",
        platform: "Apple",
        desc: "Fabric Block 2",
    },
    SensorLabel {
        key: "Tf25",
        platform: "Apple",
        desc: "Fabric Block 2 Min",
    },
    SensorLabel {
        key: "Tf26",
        platform: "Apple",
        desc: "Fabric Block 2 Max",
    },
    SensorLabel {
        key: "Tf28",
        platform: "Apple",
        desc: "Fabric Block 2 Probe 1",
    },
    SensorLabel {
        key: "Tf29",
        platform: "Apple",
        desc: "Fabric Block 2 Probe 2",
    },
    SensorLabel {
        key: "Tf2A",
        platform: "Apple",
        desc: "Fabric Block 2 Probe 3",
    },
    SensorLabel {
        key: "Tf2B",
        platform: "Apple",
        desc: "Fabric Block 2 Probe 4",
    },
    SensorLabel {
        key: "Tf2E",
        platform: "Apple",
        desc: "Fabric Block 2",
    },
    SensorLabel {
        key: "Tf34",
        platform: "Apple",
        desc: "Fabric Block 3",
    },
    SensorLabel {
        key: "Tf35",
        platform: "Apple",
        desc: "Fabric Block 3 Min",
    },
    SensorLabel {
        key: "Tf36",
        platform: "Apple",
        desc: "Fabric Block 3 Max",
    },
    SensorLabel {
        key: "Tf38",
        platform: "Apple",
        desc: "Fabric Block 3 Probe 1",
    },
    SensorLabel {
        key: "Tf39",
        platform: "Apple",
        desc: "Fabric Block 3 Probe 2",
    },
    SensorLabel {
        key: "Tf3A",
        platform: "Apple",
        desc: "Fabric Block 3 Probe 3",
    },
    SensorLabel {
        key: "Tf3B",
        platform: "Apple",
        desc: "Fabric Block 3 Probe 4",
    },
    SensorLabel {
        key: "Tf3E",
        platform: "Apple",
        desc: "Fabric Block 3",
    },
    SensorLabel {
        key: "Tf44",
        platform: "Apple",
        desc: "Fabric Block 4",
    },
    SensorLabel {
        key: "Tf45",
        platform: "Apple",
        desc: "Fabric Block 4 Min",
    },
    SensorLabel {
        key: "Tf46",
        platform: "Apple",
        desc: "Fabric Block 4 Max",
    },
    SensorLabel {
        key: "Tf48",
        platform: "Apple",
        desc: "Fabric Block 4 Probe 1",
    },
    SensorLabel {
        key: "Tf49",
        platform: "Apple",
        desc: "Fabric Block 4 Probe 2",
    },
    SensorLabel {
        key: "Tf4A",
        platform: "Apple",
        desc: "Fabric Block 4 Probe 3",
    },
    SensorLabel {
        key: "Tf4B",
        platform: "Apple",
        desc: "Fabric Block 4 Probe 4",
    },
    SensorLabel {
        key: "Tf4E",
        platform: "Apple",
        desc: "Fabric Block 4",
    },
    SensorLabel {
        key: "Th00",
        platform: "Apple",
        desc: "SoC Heatsink 1",
    },
    SensorLabel {
        key: "Th01",
        platform: "Apple",
        desc: "SoC Heatsink 1",
    },
    SensorLabel {
        key: "Th02",
        platform: "Apple",
        desc: "SoC Heatsink 1",
    },
    SensorLabel {
        key: "Th04",
        platform: "Apple",
        desc: "SoC Heatsink 2",
    },
    SensorLabel {
        key: "Th05",
        platform: "Apple",
        desc: "SoC Heatsink 2",
    },
    SensorLabel {
        key: "Th06",
        platform: "Apple",
        desc: "SoC Heatsink 2",
    },
    SensorLabel {
        key: "Th08",
        platform: "Apple",
        desc: "SoC Heatsink 3",
    },
    SensorLabel {
        key: "Th09",
        platform: "Apple",
        desc: "SoC Heatsink 3",
    },
    SensorLabel {
        key: "Th0A",
        platform: "Apple",
        desc: "SoC Heatsink 3",
    },
    SensorLabel {
        key: "Th0C",
        platform: "Apple",
        desc: "SoC Heatsink 4",
    },
    SensorLabel {
        key: "Th0D",
        platform: "Apple",
        desc: "SoC Heatsink 4",
    },
    SensorLabel {
        key: "Th0E",
        platform: "Apple",
        desc: "SoC Heatsink 4",
    },
    SensorLabel {
        key: "Th0G",
        platform: "Apple",
        desc: "SoC Heatsink 5",
    },
    SensorLabel {
        key: "Th0H",
        platform: "Apple",
        desc: "SoC Heatsink 5",
    },
    SensorLabel {
        key: "Th0I",
        platform: "Apple",
        desc: "SoC Heatsink 5",
    },
    SensorLabel {
        key: "Th0K",
        platform: "Apple",
        desc: "SoC Heatsink 6",
    },
    SensorLabel {
        key: "Th0L",
        platform: "Apple",
        desc: "SoC Heatsink 6",
    },
    SensorLabel {
        key: "Th0M",
        platform: "Apple",
        desc: "SoC Heatsink 6",
    },
    SensorLabel {
        key: "Th0O",
        platform: "Apple",
        desc: "SoC Heatsink 7",
    },
    SensorLabel {
        key: "Th0P",
        platform: "Apple",
        desc: "SoC Heatsink 7",
    },
    SensorLabel {
        key: "Th0Q",
        platform: "Apple",
        desc: "SoC Heatsink 7",
    },
    SensorLabel {
        key: "Th0S",
        platform: "Apple",
        desc: "SoC Heatsink 8",
    },
    SensorLabel {
        key: "Th0T",
        platform: "Apple",
        desc: "SoC Heatsink 8",
    },
    SensorLabel {
        key: "Th0U",
        platform: "Apple",
        desc: "SoC Heatsink 8",
    },
    SensorLabel {
        key: "TH0x",
        platform: "Apple",
        desc: "NAND",
    },
    SensorLabel {
        key: "Th20",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 1",
    },
    SensorLabel {
        key: "Th21",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 1",
    },
    SensorLabel {
        key: "Th22",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 1",
    },
    SensorLabel {
        key: "Th24",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 2",
    },
    SensorLabel {
        key: "Th25",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 2",
    },
    SensorLabel {
        key: "Th26",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 2",
    },
    SensorLabel {
        key: "Th28",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 3",
    },
    SensorLabel {
        key: "Th29",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 3",
    },
    SensorLabel {
        key: "Th2A",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 3",
    },
    SensorLabel {
        key: "Th2C",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 4",
    },
    SensorLabel {
        key: "Th2D",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 4",
    },
    SensorLabel {
        key: "Th2E",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 4",
    },
    SensorLabel {
        key: "Th2G",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 5",
    },
    SensorLabel {
        key: "Th2H",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 5",
    },
    SensorLabel {
        key: "Th2I",
        platform: "Apple",
        desc: "SoC Heatsink Die 2 5",
    },
    SensorLabel {
        key: "TPDa",
        platform: "Apple",
        desc: "Power Delivery IC 17",
    },
    SensorLabel {
        key: "TPDA",
        platform: "Apple",
        desc: "Power Delivery IC 11",
    },
    SensorLabel {
        key: "TPDb",
        platform: "Apple",
        desc: "Power Delivery IC 18",
    },
    SensorLabel {
        key: "TPDB",
        platform: "Apple",
        desc: "Power Delivery IC 12",
    },
    SensorLabel {
        key: "TPDc",
        platform: "Apple",
        desc: "Power Delivery IC 19",
    },
    SensorLabel {
        key: "TPDC",
        platform: "Apple",
        desc: "Power Delivery IC 13",
    },
    SensorLabel {
        key: "TPDd",
        platform: "Apple",
        desc: "Power Delivery IC 20",
    },
    SensorLabel {
        key: "TPDD",
        platform: "Apple",
        desc: "Power Delivery IC 14",
    },
    SensorLabel {
        key: "TPDe",
        platform: "Apple",
        desc: "Power Delivery IC 21",
    },
    SensorLabel {
        key: "TPDE",
        platform: "Apple",
        desc: "Power Delivery IC 15",
    },
    SensorLabel {
        key: "TPDf",
        platform: "Apple",
        desc: "Power Delivery IC 22",
    },
    SensorLabel {
        key: "TPDF",
        platform: "Apple",
        desc: "Power Delivery IC 16",
    },
    SensorLabel {
        key: "TPDg",
        platform: "Apple",
        desc: "Power Delivery IC 23",
    },
    SensorLabel {
        key: "TPDh",
        platform: "Apple",
        desc: "Power Delivery IC 24",
    },
    SensorLabel {
        key: "TPDi",
        platform: "Apple",
        desc: "Power Delivery IC 25",
    },
    SensorLabel {
        key: "TPDj",
        platform: "Apple",
        desc: "Power Delivery IC 26",
    },
    SensorLabel {
        key: "TPDX",
        platform: "Apple",
        desc: "Power Delivery IC Max",
    },
    SensorLabel {
        key: "TPSD",
        platform: "Apple",
        desc: "Power Supply Diode",
    },
    SensorLabel {
        key: "TPVD",
        platform: "Apple",
        desc: "Power Probe Voltage Diode",
    },
    SensorLabel {
        key: "TRDa",
        platform: "Apple",
        desc: "RF Delivery 11",
    },
    SensorLabel {
        key: "TRDb",
        platform: "Apple",
        desc: "RF Delivery 12",
    },
    SensorLabel {
        key: "TRDc",
        platform: "Apple",
        desc: "RF Delivery 13",
    },
    SensorLabel {
        key: "TRDd",
        platform: "Apple",
        desc: "RF Delivery 14",
    },
    SensorLabel {
        key: "TRDe",
        platform: "Apple",
        desc: "RF Delivery 15",
    },
    SensorLabel {
        key: "TRDf",
        platform: "Apple",
        desc: "RF Delivery 16",
    },
    SensorLabel {
        key: "TRDg",
        platform: "Apple",
        desc: "RF Delivery 17",
    },
    SensorLabel {
        key: "TRDh",
        platform: "Apple",
        desc: "RF Delivery 18",
    },
    SensorLabel {
        key: "TRDi",
        platform: "Apple",
        desc: "RF Delivery 19",
    },
    SensorLabel {
        key: "TRDj",
        platform: "Apple",
        desc: "RF Delivery 20",
    },
    SensorLabel {
        key: "TRDX",
        platform: "Apple",
        desc: "RF Delivery Max",
    },
    SensorLabel {
        key: "TS0P",
        platform: "Apple",
        desc: "SSD Proximity 1",
    },
    SensorLabel {
        key: "TS1P",
        platform: "Apple",
        desc: "SSD Proximity 2",
    },
    SensorLabel {
        key: "TSG1",
        platform: "Apple",
        desc: "Sensor Group 1",
    },
    SensorLabel {
        key: "TSG2",
        platform: "Apple",
        desc: "Sensor Group 2",
    },
    SensorLabel {
        key: "TSVR",
        platform: "Apple",
        desc: "SoC Regulator V",
    },
    SensorLabel {
        key: "TSWR",
        platform: "Apple",
        desc: "SoC Regulator W",
    },
    SensorLabel {
        key: "TSXR",
        platform: "Apple",
        desc: "SoC Regulator X",
    },
    SensorLabel {
        key: "TT0P",
        platform: "Apple",
        desc: "Thunderbolt Proximity",
    },
    SensorLabel {
        key: "TVh0",
        platform: "Apple",
        desc: "Virtual Memory h0",
    },
    SensorLabel {
        key: "TVh1",
        platform: "Apple",
        desc: "Virtual Memory h1",
    },
    SensorLabel {
        key: "TVh2",
        platform: "Apple",
        desc: "Virtual Memory h2",
    },
    SensorLabel {
        key: "TVm0",
        platform: "Apple",
        desc: "Virtual Memory m0",
    },
    SensorLabel {
        key: "TVM0",
        platform: "Apple",
        desc: "Virtual Memory 0",
    },
    SensorLabel {
        key: "TVm1",
        platform: "Apple",
        desc: "Virtual Memory m1",
    },
    SensorLabel {
        key: "TVm2",
        platform: "Apple",
        desc: "Virtual Memory m2",
    },
    SensorLabel {
        key: "TVM4",
        platform: "Apple",
        desc: "Virtual Memory 4",
    },
    SensorLabel {
        key: "TVMC",
        platform: "Apple",
        desc: "Virtual Memory Cluster",
    },
    SensorLabel {
        key: "TVMr",
        platform: "Apple",
        desc: "Virtual Memory r",
    },
    SensorLabel {
        key: "TVMR",
        platform: "Apple",
        desc: "Virtual Memory",
    },
    SensorLabel {
        key: "TVms",
        platform: "Apple",
        desc: "Virtual Memory Summary",
    },
    SensorLabel {
        key: "TVmS",
        platform: "Apple",
        desc: "Virtual Memory Summary",
    },
    SensorLabel {
        key: "TVMX",
        platform: "Apple",
        desc: "Virtual Memory Summary",
    },
    SensorLabel {
        key: "TVSx",
        platform: "Apple",
        desc: "Virtual Sensor x",
    },
    SensorLabel {
        key: "TVV0",
        platform: "Apple",
        desc: "Virtual Voltage",
    },
    SensorLabel {
        key: "Te0a",
        platform: "M1 Base",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te0b",
        platform: "M1 Base",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te0x",
        platform: "M1 Base",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te0z",
        platform: "M1 Base",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te3a",
        platform: "M1 Base",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te3b",
        platform: "M1 Base",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te3x",
        platform: "M1 Base",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te3z",
        platform: "M1 Base",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Th1a",
        platform: "M1 Base",
        desc: "GPU Group 1",
    },
    SensorLabel {
        key: "Th1b",
        platform: "M1 Base",
        desc: "GPU Group 1",
    },
    SensorLabel {
        key: "Th1x",
        platform: "M1 Base",
        desc: "GPU Group 1",
    },
    SensorLabel {
        key: "Th1z",
        platform: "M1 Base",
        desc: "GPU Group 1",
    },
    SensorLabel {
        key: "Tp2a",
        platform: "M1 Base",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp2b",
        platform: "M1 Base",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp2x",
        platform: "M1 Base",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp2z",
        platform: "M1 Base",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp3a",
        platform: "M1 Base",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp3b",
        platform: "M1 Base",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp3x",
        platform: "M1 Base",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp3z",
        platform: "M1 Base",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp4a",
        platform: "M1 Base",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp4b",
        platform: "M1 Base",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp4x",
        platform: "M1 Base",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp4z",
        platform: "M1 Base",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp5a",
        platform: "M1 Base",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp5b",
        platform: "M1 Base",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp5x",
        platform: "M1 Base",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp5z",
        platform: "M1 Base",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp7a",
        platform: "M1 Base",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp7b",
        platform: "M1 Base",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp7x",
        platform: "M1 Base",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp7z",
        platform: "M1 Base",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp8a",
        platform: "M1 Base",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp8b",
        platform: "M1 Base",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp8x",
        platform: "M1 Base",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp8z",
        platform: "M1 Base",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp9a",
        platform: "M1 Base",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp9b",
        platform: "M1 Base",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp9x",
        platform: "M1 Base",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp9z",
        platform: "M1 Base",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Ts1a",
        platform: "M1 Base",
        desc: "GPU Group 2",
    },
    SensorLabel {
        key: "Ts1b",
        platform: "M1 Base",
        desc: "GPU Group 2",
    },
    SensorLabel {
        key: "Ts1x",
        platform: "M1 Base",
        desc: "GPU Group 2",
    },
    SensorLabel {
        key: "Ts1z",
        platform: "M1 Base",
        desc: "GPU Group 2",
    },
    SensorLabel {
        key: "Tp20",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp21",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp22",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp24",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp25",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp26",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp28",
        platform: "M1 Ultra",
        desc: "CPU Efficiency Core 3",
    },
    SensorLabel {
        key: "Tp29",
        platform: "M1 Ultra",
        desc: "CPU Efficiency Core 3",
    },
    SensorLabel {
        key: "Tp2a",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 16",
    },
    SensorLabel {
        key: "Tp2A",
        platform: "M1 Ultra",
        desc: "CPU Efficiency Core 3",
    },
    SensorLabel {
        key: "Tp2b",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 16",
    },
    SensorLabel {
        key: "Tp2c",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 16",
    },
    SensorLabel {
        key: "Tp2C",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 11",
    },
    SensorLabel {
        key: "Tp2D",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 11",
    },
    SensorLabel {
        key: "Tp2E",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 11",
    },
    SensorLabel {
        key: "Tp2G",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 12",
    },
    SensorLabel {
        key: "Tp2H",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 12",
    },
    SensorLabel {
        key: "Tp2I",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 12",
    },
    SensorLabel {
        key: "Tp2K",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 13",
    },
    SensorLabel {
        key: "Tp2L",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 13",
    },
    SensorLabel {
        key: "Tp2M",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 13",
    },
    SensorLabel {
        key: "Tp2O",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 14",
    },
    SensorLabel {
        key: "Tp2P",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 14",
    },
    SensorLabel {
        key: "Tp2Q",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 14",
    },
    SensorLabel {
        key: "Tp2S",
        platform: "M1 Ultra",
        desc: "CPU Efficiency Core 4",
    },
    SensorLabel {
        key: "Tp2T",
        platform: "M1 Ultra",
        desc: "CPU Efficiency Core 4",
    },
    SensorLabel {
        key: "Tp2U",
        platform: "M1 Ultra",
        desc: "CPU Efficiency Core 4",
    },
    SensorLabel {
        key: "Tp2W",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 15",
    },
    SensorLabel {
        key: "Tp2X",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 15",
    },
    SensorLabel {
        key: "Tp2Y",
        platform: "M1 Ultra",
        desc: "CPU Performance Core 15",
    },
    SensorLabel {
        key: "Td00",
        platform: "M1",
        desc: "SoC Diode Group 1",
    },
    SensorLabel {
        key: "Td01",
        platform: "M1",
        desc: "SoC Diode Group 1",
    },
    SensorLabel {
        key: "Td02",
        platform: "M1",
        desc: "SoC Diode Group 1",
    },
    SensorLabel {
        key: "Td04",
        platform: "M1",
        desc: "SoC Diode Group 2",
    },
    SensorLabel {
        key: "Td05",
        platform: "M1",
        desc: "SoC Diode Group 2",
    },
    SensorLabel {
        key: "Td06",
        platform: "M1",
        desc: "SoC Diode Group 2",
    },
    SensorLabel {
        key: "Td08",
        platform: "M1",
        desc: "SoC Diode Group 3",
    },
    SensorLabel {
        key: "Td09",
        platform: "M1",
        desc: "SoC Diode Group 3",
    },
    SensorLabel {
        key: "Td0A",
        platform: "M1",
        desc: "SoC Diode Group 3",
    },
    SensorLabel {
        key: "Td0C",
        platform: "M1",
        desc: "SoC Diode Group 4",
    },
    SensorLabel {
        key: "Td0D",
        platform: "M1",
        desc: "SoC Diode Group 4",
    },
    SensorLabel {
        key: "Td0E",
        platform: "M1",
        desc: "SoC Diode Group 4",
    },
    SensorLabel {
        key: "Td0G",
        platform: "M1",
        desc: "SoC Diode Group 5",
    },
    SensorLabel {
        key: "Td0H",
        platform: "M1",
        desc: "SoC Diode Group 5",
    },
    SensorLabel {
        key: "Td0I",
        platform: "M1",
        desc: "SoC Diode Group 5",
    },
    SensorLabel {
        key: "Td0K",
        platform: "M1",
        desc: "SoC Diode Group 6",
    },
    SensorLabel {
        key: "Td0L",
        platform: "M1",
        desc: "SoC Diode Group 6",
    },
    SensorLabel {
        key: "Td0M",
        platform: "M1",
        desc: "SoC Diode Group 6",
    },
    SensorLabel {
        key: "Te00",
        platform: "M1",
        desc: "CPU Die 1",
    },
    SensorLabel {
        key: "Te01",
        platform: "M1",
        desc: "CPU Die 1",
    },
    SensorLabel {
        key: "Te02",
        platform: "M1",
        desc: "CPU Die 1",
    },
    SensorLabel {
        key: "Te20",
        platform: "M1",
        desc: "CPU Die 2",
    },
    SensorLabel {
        key: "Te21",
        platform: "M1",
        desc: "CPU Die 2",
    },
    SensorLabel {
        key: "Tg04",
        platform: "M1",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg05",
        platform: "M1",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg0a",
        platform: "M1",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0b",
        platform: "M1",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0C",
        platform: "M1",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0D",
        platform: "M1",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0i",
        platform: "M1",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg0j",
        platform: "M1",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg0K",
        platform: "M1",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0L",
        platform: "M1",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0q",
        platform: "M1",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg0r",
        platform: "M1",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg0S",
        platform: "M1",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0T",
        platform: "M1",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0y",
        platform: "M1",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tg0z",
        platform: "M1",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tm00",
        platform: "M1",
        desc: "Memory 1",
    },
    SensorLabel {
        key: "Tm01",
        platform: "M1",
        desc: "Memory 1",
    },
    SensorLabel {
        key: "Tm02",
        platform: "M1",
        desc: "Memory 1",
    },
    SensorLabel {
        key: "Tm04",
        platform: "M1",
        desc: "Memory 2",
    },
    SensorLabel {
        key: "Tm05",
        platform: "M1",
        desc: "Memory 2",
    },
    SensorLabel {
        key: "Tm06",
        platform: "M1",
        desc: "Memory 2",
    },
    SensorLabel {
        key: "Tm08",
        platform: "M1",
        desc: "Memory 3",
    },
    SensorLabel {
        key: "Tm09",
        platform: "M1",
        desc: "Memory 3",
    },
    SensorLabel {
        key: "Tm0A",
        platform: "M1",
        desc: "Memory 3",
    },
    SensorLabel {
        key: "Tm0C",
        platform: "M1",
        desc: "Memory 4",
    },
    SensorLabel {
        key: "Tm0D",
        platform: "M1",
        desc: "Memory 4",
    },
    SensorLabel {
        key: "Tm0E",
        platform: "M1",
        desc: "Memory 4",
    },
    SensorLabel {
        key: "Tp00",
        platform: "M1",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp01",
        platform: "M1",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp02",
        platform: "M1",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp04",
        platform: "M1",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp05",
        platform: "M1",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp06",
        platform: "M1",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp08",
        platform: "M1",
        desc: "CPU Efficiency Core 1",
    },
    SensorLabel {
        key: "Tp09",
        platform: "M1",
        desc: "CPU Efficiency Core 1",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M1",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0A",
        platform: "M1",
        desc: "CPU Efficiency Core 1",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M1",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M1",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "M1",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp0D",
        platform: "M1",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp0E",
        platform: "M1",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp0G",
        platform: "M1",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp0H",
        platform: "M1",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp0I",
        platform: "M1",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp0K",
        platform: "M1",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp0L",
        platform: "M1",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp0M",
        platform: "M1",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp0O",
        platform: "M1",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0P",
        platform: "M1",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0Q",
        platform: "M1",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0S",
        platform: "M1",
        desc: "CPU Efficiency Core 2",
    },
    SensorLabel {
        key: "Tp0T",
        platform: "M1",
        desc: "CPU Efficiency Core 2",
    },
    SensorLabel {
        key: "Tp0U",
        platform: "M1",
        desc: "CPU Efficiency Core 2",
    },
    SensorLabel {
        key: "Tp0W",
        platform: "M1",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0X",
        platform: "M1",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0Y",
        platform: "M1",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "TpDa",
        platform: "M1",
        desc: "Power Delivery IC Die 2 11",
    },
    SensorLabel {
        key: "TpDb",
        platform: "M1",
        desc: "Power Delivery IC Die 2 12",
    },
    SensorLabel {
        key: "TpDc",
        platform: "M1",
        desc: "Power Delivery IC Die 2 13",
    },
    SensorLabel {
        key: "TpDd",
        platform: "M1",
        desc: "Power Delivery IC Die 2 14",
    },
    SensorLabel {
        key: "TpDe",
        platform: "M1",
        desc: "Power Delivery IC Die 2 15",
    },
    SensorLabel {
        key: "TpDf",
        platform: "M1",
        desc: "Power Delivery IC Die 2 16",
    },
    SensorLabel {
        key: "TpDg",
        platform: "M1",
        desc: "Power Delivery IC Die 2 17",
    },
    SensorLabel {
        key: "TpDh",
        platform: "M1",
        desc: "Power Delivery IC Die 2 18",
    },
    SensorLabel {
        key: "TpDi",
        platform: "M1",
        desc: "Power Delivery IC Die 2 19",
    },
    SensorLabel {
        key: "TpDj",
        platform: "M1",
        desc: "Power Delivery IC Die 2 20",
    },
    SensorLabel {
        key: "TpDX",
        platform: "M1",
        desc: "Power Delivery IC Die 2 Max",
    },
    SensorLabel {
        key: "TrDa",
        platform: "M1",
        desc: "RF Delivery Die 2 11",
    },
    SensorLabel {
        key: "TrDb",
        platform: "M1",
        desc: "RF Delivery Die 2 12",
    },
    SensorLabel {
        key: "TrDc",
        platform: "M1",
        desc: "RF Delivery Die 2 13",
    },
    SensorLabel {
        key: "TrDd",
        platform: "M1",
        desc: "RF Delivery Die 2 14",
    },
    SensorLabel {
        key: "TrDe",
        platform: "M1",
        desc: "RF Delivery Die 2 15",
    },
    SensorLabel {
        key: "TrDf",
        platform: "M1",
        desc: "RF Delivery Die 2 16",
    },
    SensorLabel {
        key: "TrDg",
        platform: "M1",
        desc: "RF Delivery Die 2 17",
    },
    SensorLabel {
        key: "TrDh",
        platform: "M1",
        desc: "RF Delivery Die 2 18",
    },
    SensorLabel {
        key: "TrDi",
        platform: "M1",
        desc: "RF Delivery Die 2 19",
    },
    SensorLabel {
        key: "TrDj",
        platform: "M1",
        desc: "RF Delivery Die 2 20",
    },
    SensorLabel {
        key: "TrDX",
        platform: "M1",
        desc: "RF Delivery Die 2 Max",
    },
    SensorLabel {
        key: "Ts00",
        platform: "M1",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts01",
        platform: "M1",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts02",
        platform: "M1",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts04",
        platform: "M1",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts05",
        platform: "M1",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts06",
        platform: "M1",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts0P",
        platform: "M1",
        desc: "SSD Controller 1",
    },
    SensorLabel {
        key: "Ts1P",
        platform: "M1",
        desc: "SSD Controller 2",
    },
    SensorLabel {
        key: "Ts20",
        platform: "M1",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts21",
        platform: "M1",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts22",
        platform: "M1",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts24",
        platform: "M1",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts25",
        platform: "M1",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts26",
        platform: "M1",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M2 Base",
        desc: "CPU Performance Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M2 Base",
        desc: "CPU Performance Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M2 Base",
        desc: "CPU Performance Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tp0e",
        platform: "M2 Base",
        desc: "CPU Core Group 1",
    },
    SensorLabel {
        key: "Tp0f",
        platform: "M2 Base",
        desc: "CPU Core Group 1",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M2 Base",
        desc: "CPU Core Group 1",
    },
    SensorLabel {
        key: "Tp0i",
        platform: "M2 Base",
        desc: "CPU Core Group 2",
    },
    SensorLabel {
        key: "Tp0j",
        platform: "M2 Base",
        desc: "CPU Core Group 2",
    },
    SensorLabel {
        key: "Tp0k",
        platform: "M2 Base",
        desc: "CPU Core Group 2",
    },
    SensorLabel {
        key: "Tp0m",
        platform: "M2 Base",
        desc: "CPU Core Group 3",
    },
    SensorLabel {
        key: "Tp0n",
        platform: "M2 Base",
        desc: "CPU Core Group 3",
    },
    SensorLabel {
        key: "Tp0o",
        platform: "M2 Base",
        desc: "CPU Core Group 3",
    },
    SensorLabel {
        key: "Tp0q",
        platform: "M2 Base",
        desc: "CPU Core Group 4",
    },
    SensorLabel {
        key: "Tp0r",
        platform: "M2 Base",
        desc: "CPU Core Group 4",
    },
    SensorLabel {
        key: "Tp0s",
        platform: "M2 Base",
        desc: "CPU Core Group 4",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M2 Max",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M2 Max",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M2 Max",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0e",
        platform: "M2 Max",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0f",
        platform: "M2 Max",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M2 Max",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0i",
        platform: "M2 Max",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0j",
        platform: "M2 Max",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0k",
        platform: "M2 Max",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M2 Pro",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M2 Pro",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M2 Pro",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0e",
        platform: "M2 Pro",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0f",
        platform: "M2 Pro",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M2 Pro",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0i",
        platform: "M2 Pro",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0j",
        platform: "M2 Pro",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0k",
        platform: "M2 Pro",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M2 Ultra",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M2 Ultra",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M2 Ultra",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0e",
        platform: "M2 Ultra",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0f",
        platform: "M2 Ultra",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M2 Ultra",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0i",
        platform: "M2 Ultra",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0j",
        platform: "M2 Ultra",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0k",
        platform: "M2 Ultra",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Te04",
        platform: "M2",
        desc: "CPU Efficiency Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Te05",
        platform: "M2",
        desc: "CPU Efficiency Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Te06",
        platform: "M2",
        desc: "CPU Efficiency Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tg0e",
        platform: "M2",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg0f",
        platform: "M2",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg0i",
        platform: "M2",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0j",
        platform: "M2",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0m",
        platform: "M2",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0n",
        platform: "M2",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0q",
        platform: "M2",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0r",
        platform: "M2",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0W",
        platform: "M2",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0X",
        platform: "M2",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg1g",
        platform: "M2",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg1h",
        platform: "M2",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg1k",
        platform: "M2",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg1l",
        platform: "M2",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg2e",
        platform: "M2",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg2f",
        platform: "M2",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg2W",
        platform: "M2",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg2X",
        platform: "M2",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg3Y",
        platform: "M2",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tg3Z",
        platform: "M2",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tp00",
        platform: "M2",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp01",
        platform: "M2",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp02",
        platform: "M2",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp04",
        platform: "M2",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp05",
        platform: "M2",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp06",
        platform: "M2",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp08",
        platform: "M2",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp09",
        platform: "M2",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp0A",
        platform: "M2",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "M2",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp0D",
        platform: "M2",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp0E",
        platform: "M2",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp0W",
        platform: "M2",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp0X",
        platform: "M2",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp0Y",
        platform: "M2",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp16",
        platform: "M2",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp17",
        platform: "M2",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp18",
        platform: "M2",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp1A",
        platform: "M2",
        desc: "CPU Performance Probe Group 1",
    },
    SensorLabel {
        key: "Tp1B",
        platform: "M2",
        desc: "CPU Performance Probe Group 1",
    },
    SensorLabel {
        key: "Tp1C",
        platform: "M2",
        desc: "CPU Performance Probe Group 1",
    },
    SensorLabel {
        key: "Tp1E",
        platform: "M2",
        desc: "CPU Performance Probe Group 2",
    },
    SensorLabel {
        key: "Tp1F",
        platform: "M2",
        desc: "CPU Performance Probe Group 2",
    },
    SensorLabel {
        key: "Tp1g",
        platform: "M2",
        desc: "CPU Performance Probe Group 5",
    },
    SensorLabel {
        key: "Tp1G",
        platform: "M2",
        desc: "CPU Performance Probe Group 2",
    },
    SensorLabel {
        key: "Tp1h",
        platform: "M2",
        desc: "CPU Performance Probe Group 5",
    },
    SensorLabel {
        key: "Tp1i",
        platform: "M2",
        desc: "CPU Performance Probe Group 5",
    },
    SensorLabel {
        key: "Tp1I",
        platform: "M2",
        desc: "CPU Performance Probe Group 3",
    },
    SensorLabel {
        key: "Tp1J",
        platform: "M2",
        desc: "CPU Performance Probe Group 3",
    },
    SensorLabel {
        key: "Tp1k",
        platform: "M2",
        desc: "CPU Performance Probe Group 6",
    },
    SensorLabel {
        key: "Tp1K",
        platform: "M2",
        desc: "CPU Performance Probe Group 3",
    },
    SensorLabel {
        key: "Tp1l",
        platform: "M2",
        desc: "CPU Performance Probe Group 6",
    },
    SensorLabel {
        key: "Tp1m",
        platform: "M2",
        desc: "CPU Performance Probe Group 6",
    },
    SensorLabel {
        key: "Tp1M",
        platform: "M2",
        desc: "CPU Performance Probe Group 4",
    },
    SensorLabel {
        key: "Tp1N",
        platform: "M2",
        desc: "CPU Performance Probe Group 4",
    },
    SensorLabel {
        key: "Tp1o",
        platform: "M2",
        desc: "CPU Performance Probe Group 7",
    },
    SensorLabel {
        key: "Tp1O",
        platform: "M2",
        desc: "CPU Performance Probe Group 4",
    },
    SensorLabel {
        key: "Tp1p",
        platform: "M2",
        desc: "CPU Performance Probe Group 7",
    },
    SensorLabel {
        key: "Tp1q",
        platform: "M2",
        desc: "CPU Performance Probe Group 7",
    },
    SensorLabel {
        key: "Tp1s",
        platform: "M2",
        desc: "CPU Performance Probe Group 8",
    },
    SensorLabel {
        key: "Tp1t",
        platform: "M2",
        desc: "CPU Performance Probe Group 8",
    },
    SensorLabel {
        key: "Tp1u",
        platform: "M2",
        desc: "CPU Performance Probe Group 8",
    },
    SensorLabel {
        key: "Tp2G",
        platform: "M2",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp2H",
        platform: "M2",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp2I",
        platform: "M2",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Ts0a",
        platform: "M2",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0b",
        platform: "M2",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0c",
        platform: "M2",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0C",
        platform: "M2",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts0D",
        platform: "M2",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts0e",
        platform: "M2",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts0E",
        platform: "M2",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts0f",
        platform: "M2",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts0g",
        platform: "M2",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts0K",
        platform: "M2",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts0L",
        platform: "M2",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts0M",
        platform: "M2",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts0O",
        platform: "M2",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts0P",
        platform: "M2",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts0Q",
        platform: "M2",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts0S",
        platform: "M2",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0T",
        platform: "M2",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0U",
        platform: "M2",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0W",
        platform: "M2",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0X",
        platform: "M2",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0Y",
        platform: "M2",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts1P",
        platform: "M2",
        desc: "SSD Controller 2",
    },
    SensorLabel {
        key: "TsOP",
        platform: "M2",
        desc: "SSD Controller 3",
    },
    SensorLabel {
        key: "Te04",
        platform: "M3 Base",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te05",
        platform: "M3 Base",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te06",
        platform: "M3 Base",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te0K",
        platform: "M3 Base",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0L",
        platform: "M3 Base",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0M",
        platform: "M3 Base",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0O",
        platform: "M3 Base",
        desc: "CPU Efficiency Probe 1",
    },
    SensorLabel {
        key: "Te0P",
        platform: "M3 Base",
        desc: "CPU Efficiency Probe 1",
    },
    SensorLabel {
        key: "Tg0a",
        platform: "M3 Base",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0b",
        platform: "M3 Base",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0i",
        platform: "M3 Base",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0j",
        platform: "M3 Base",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0O",
        platform: "M3 Base",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg0P",
        platform: "M3 Base",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg0W",
        platform: "M3 Base",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0X",
        platform: "M3 Base",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tm0B",
        platform: "M3 Base",
        desc: "Memory B",
    },
    SensorLabel {
        key: "Tp00",
        platform: "M3 Base",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp01",
        platform: "M3 Base",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp02",
        platform: "M3 Base",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp04",
        platform: "M3 Base",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp05",
        platform: "M3 Base",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp06",
        platform: "M3 Base",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp08",
        platform: "M3 Base",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp09",
        platform: "M3 Base",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M3 Base",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp0A",
        platform: "M3 Base",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M3 Base",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M3 Base",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "M3 Base",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0D",
        platform: "M3 Base",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0e",
        platform: "M3 Base",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp0E",
        platform: "M3 Base",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0f",
        platform: "M3 Base",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M3 Base",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp0G",
        platform: "M3 Base",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0H",
        platform: "M3 Base",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0i",
        platform: "M3 Base",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp0I",
        platform: "M3 Base",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0j",
        platform: "M3 Base",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp0k",
        platform: "M3 Base",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp0K",
        platform: "M3 Base",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0L",
        platform: "M3 Base",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0m",
        platform: "M3 Base",
        desc: "CPU Performance Group 13",
    },
    SensorLabel {
        key: "Tp0M",
        platform: "M3 Base",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0n",
        platform: "M3 Base",
        desc: "CPU Performance Group 13",
    },
    SensorLabel {
        key: "Tp0o",
        platform: "M3 Base",
        desc: "CPU Performance Group 13",
    },
    SensorLabel {
        key: "Tp0O",
        platform: "M3 Base",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0P",
        platform: "M3 Base",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0q",
        platform: "M3 Base",
        desc: "CPU Performance Group 14",
    },
    SensorLabel {
        key: "Tp0Q",
        platform: "M3 Base",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0r",
        platform: "M3 Base",
        desc: "CPU Performance Group 14",
    },
    SensorLabel {
        key: "Tp0s",
        platform: "M3 Base",
        desc: "CPU Performance Group 14",
    },
    SensorLabel {
        key: "Tp0S",
        platform: "M3 Base",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0T",
        platform: "M3 Base",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0u",
        platform: "M3 Base",
        desc: "CPU Performance Group 15",
    },
    SensorLabel {
        key: "Tp0U",
        platform: "M3 Base",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0v",
        platform: "M3 Base",
        desc: "CPU Performance Group 15",
    },
    SensorLabel {
        key: "Tp0w",
        platform: "M3 Base",
        desc: "CPU Performance Group 15",
    },
    SensorLabel {
        key: "Tp0W",
        platform: "M3 Base",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp0X",
        platform: "M3 Base",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp0y",
        platform: "M3 Base",
        desc: "CPU Performance Group 16",
    },
    SensorLabel {
        key: "Tp0Y",
        platform: "M3 Base",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp0z",
        platform: "M3 Base",
        desc: "CPU Performance Group 16",
    },
    SensorLabel {
        key: "Tp10",
        platform: "M3 Base",
        desc: "CPU Performance Group 16",
    },
    SensorLabel {
        key: "Tp12",
        platform: "M3 Base",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp13",
        platform: "M3 Base",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp14",
        platform: "M3 Base",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp16",
        platform: "M3 Base",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp17",
        platform: "M3 Base",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp18",
        platform: "M3 Base",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp1E",
        platform: "M3 Base",
        desc: "CPU Performance Bank Max 1",
    },
    SensorLabel {
        key: "Tp1F",
        platform: "M3 Base",
        desc: "CPU Performance Bank Max 1",
    },
    SensorLabel {
        key: "Tp1H",
        platform: "M3 Base",
        desc: "CPU Cluster Probe Max",
    },
    SensorLabel {
        key: "Tp1I",
        platform: "M3 Base",
        desc: "CPU Cluster Probe Max",
    },
    SensorLabel {
        key: "Tp1K",
        platform: "M3 Base",
        desc: "CPU Performance Bank Max 2",
    },
    SensorLabel {
        key: "Tp1L",
        platform: "M3 Base",
        desc: "CPU Performance Bank Max 2",
    },
    SensorLabel {
        key: "Ts0G",
        platform: "M3 Base",
        desc: "SSD 9",
    },
    SensorLabel {
        key: "Ts0H",
        platform: "M3 Base",
        desc: "SSD 9",
    },
    SensorLabel {
        key: "Ts0I",
        platform: "M3 Base",
        desc: "SSD 9",
    },
    SensorLabel {
        key: "Ts0S",
        platform: "M3 Base",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0T",
        platform: "M3 Base",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0U",
        platform: "M3 Base",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0W",
        platform: "M3 Base",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ts0X",
        platform: "M3 Base",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Te04",
        platform: "M3 Max",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te05",
        platform: "M3 Max",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te06",
        platform: "M3 Max",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te0K",
        platform: "M3 Max",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0L",
        platform: "M3 Max",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0M",
        platform: "M3 Max",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0P",
        platform: "M3 Max",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te0S",
        platform: "M3 Max",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0T",
        platform: "M3 Max",
        desc: "CPU Efficiency Cluster Aggregate 2",
    },
    SensorLabel {
        key: "Tp04",
        platform: "M3 Max",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp05",
        platform: "M3 Max",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp06",
        platform: "M3 Max",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M3 Max",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M3 Max",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M3 Max",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "M3 Max",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0D",
        platform: "M3 Max",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0E",
        platform: "M3 Max",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M3 Max",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0h",
        platform: "M3 Max",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0i",
        platform: "M3 Max",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0K",
        platform: "M3 Max",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0L",
        platform: "M3 Max",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0m",
        platform: "M3 Max",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0M",
        platform: "M3 Max",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0n",
        platform: "M3 Max",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0o",
        platform: "M3 Max",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0R",
        platform: "M3 Max",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0S",
        platform: "M3 Max",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0T",
        platform: "M3 Max",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0u",
        platform: "M3 Max",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp0U",
        platform: "M3 Max",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0v",
        platform: "M3 Max",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp0V",
        platform: "M3 Max",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0w",
        platform: "M3 Max",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp0W",
        platform: "M3 Max",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0y",
        platform: "M3 Max",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp0z",
        platform: "M3 Max",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp10",
        platform: "M3 Max",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp16",
        platform: "M3 Max",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp17",
        platform: "M3 Max",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp18",
        platform: "M3 Max",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp1E",
        platform: "M3 Max",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp1F",
        platform: "M3 Max",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp1G",
        platform: "M3 Max",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp1I",
        platform: "M3 Max",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp1J",
        platform: "M3 Max",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp1K",
        platform: "M3 Max",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp1Q",
        platform: "M3 Max",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp1R",
        platform: "M3 Max",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp1S",
        platform: "M3 Max",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp3O",
        platform: "M3 Max",
        desc: "CPU Performance Bank Max 1",
    },
    SensorLabel {
        key: "Tp3P",
        platform: "M3 Max",
        desc: "CPU Performance Bank Max 1",
    },
    SensorLabel {
        key: "Tp3S",
        platform: "M3 Max",
        desc: "CPU Cluster Probe Max",
    },
    SensorLabel {
        key: "Tp3T",
        platform: "M3 Max",
        desc: "CPU Cluster Probe Max",
    },
    SensorLabel {
        key: "Tp3W",
        platform: "M3 Max",
        desc: "CPU Performance Bank Max 2",
    },
    SensorLabel {
        key: "Tp3X",
        platform: "M3 Max",
        desc: "CPU Performance Bank Max 2",
    },
    SensorLabel {
        key: "Ts0R",
        platform: "M3 Max",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0S",
        platform: "M3 Max",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0T",
        platform: "M3 Max",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0U",
        platform: "M3 Max",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ts0V",
        platform: "M3 Max",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ts0W",
        platform: "M3 Max",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Te04",
        platform: "M3 Pro",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te05",
        platform: "M3 Pro",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te06",
        platform: "M3 Pro",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te0G",
        platform: "M3 Pro",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0H",
        platform: "M3 Pro",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0I",
        platform: "M3 Pro",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0P",
        platform: "M3 Pro",
        desc: "CPU Efficiency Probe 1",
    },
    SensorLabel {
        key: "Te0R",
        platform: "M3 Pro",
        desc: "CPU Efficiency Group 3",
    },
    SensorLabel {
        key: "Te0S",
        platform: "M3 Pro",
        desc: "CPU Efficiency Group 3",
    },
    SensorLabel {
        key: "Te0T",
        platform: "M3 Pro",
        desc: "CPU Efficiency Group 3",
    },
    SensorLabel {
        key: "Te0U",
        platform: "M3 Pro",
        desc: "CPU Efficiency Group 3",
    },
    SensorLabel {
        key: "Tp04",
        platform: "M3 Pro",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp05",
        platform: "M3 Pro",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp06",
        platform: "M3 Pro",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M3 Pro",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M3 Pro",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M3 Pro",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "M3 Pro",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0D",
        platform: "M3 Pro",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0E",
        platform: "M3 Pro",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M3 Pro",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0h",
        platform: "M3 Pro",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0i",
        platform: "M3 Pro",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0K",
        platform: "M3 Pro",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0L",
        platform: "M3 Pro",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0m",
        platform: "M3 Pro",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0M",
        platform: "M3 Pro",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0n",
        platform: "M3 Pro",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0o",
        platform: "M3 Pro",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0R",
        platform: "M3 Pro",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0S",
        platform: "M3 Pro",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0T",
        platform: "M3 Pro",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0u",
        platform: "M3 Pro",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp0U",
        platform: "M3 Pro",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0v",
        platform: "M3 Pro",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp0V",
        platform: "M3 Pro",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0w",
        platform: "M3 Pro",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp0W",
        platform: "M3 Pro",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0y",
        platform: "M3 Pro",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp0z",
        platform: "M3 Pro",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp10",
        platform: "M3 Pro",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp16",
        platform: "M3 Pro",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp17",
        platform: "M3 Pro",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp18",
        platform: "M3 Pro",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp1E",
        platform: "M3 Pro",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp1F",
        platform: "M3 Pro",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp1G",
        platform: "M3 Pro",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp1I",
        platform: "M3 Pro",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp1J",
        platform: "M3 Pro",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp1K",
        platform: "M3 Pro",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp1Q",
        platform: "M3 Pro",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp1R",
        platform: "M3 Pro",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp1S",
        platform: "M3 Pro",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp3O",
        platform: "M3 Pro",
        desc: "CPU Performance Bank Max 1",
    },
    SensorLabel {
        key: "Tp3P",
        platform: "M3 Pro",
        desc: "CPU Performance Bank Max 1",
    },
    SensorLabel {
        key: "Tp3S",
        platform: "M3 Pro",
        desc: "CPU Cluster Probe Max",
    },
    SensorLabel {
        key: "Tp3T",
        platform: "M3 Pro",
        desc: "CPU Cluster Probe Max",
    },
    SensorLabel {
        key: "Tp3W",
        platform: "M3 Pro",
        desc: "CPU Performance Bank Max 2",
    },
    SensorLabel {
        key: "Tp3X",
        platform: "M3 Pro",
        desc: "CPU Performance Bank Max 2",
    },
    SensorLabel {
        key: "Te04",
        platform: "M3 Ultra",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te05",
        platform: "M3 Ultra",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te06",
        platform: "M3 Ultra",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te0K",
        platform: "M3 Ultra",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0L",
        platform: "M3 Ultra",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0M",
        platform: "M3 Ultra",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0P",
        platform: "M3 Ultra",
        desc: "CPU Efficiency Group 1",
    },
    SensorLabel {
        key: "Te0S",
        platform: "M3 Ultra",
        desc: "CPU Efficiency Group 2",
    },
    SensorLabel {
        key: "Te0T",
        platform: "M3 Ultra",
        desc: "CPU Efficiency Cluster Aggregate 2",
    },
    SensorLabel {
        key: "Tp04",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp05",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp06",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 6",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0D",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0E",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0h",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0i",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 7",
    },
    SensorLabel {
        key: "Tp0K",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0L",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0m",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0M",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0n",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0o",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 8",
    },
    SensorLabel {
        key: "Tp0R",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0S",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0T",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0u",
        platform: "M3 Ultra",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp0U",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0v",
        platform: "M3 Ultra",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp0V",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0w",
        platform: "M3 Ultra",
        desc: "CPU Cluster Probe 1",
    },
    SensorLabel {
        key: "Tp0W",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 5",
    },
    SensorLabel {
        key: "Tp0y",
        platform: "M3 Ultra",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp0z",
        platform: "M3 Ultra",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp10",
        platform: "M3 Ultra",
        desc: "CPU Cluster Probe 2",
    },
    SensorLabel {
        key: "Tp16",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp17",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp18",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 9",
    },
    SensorLabel {
        key: "Tp1E",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp1F",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp1G",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 10",
    },
    SensorLabel {
        key: "Tp1I",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp1J",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp1K",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 11",
    },
    SensorLabel {
        key: "Tp1Q",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp1R",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp1S",
        platform: "M3 Ultra",
        desc: "CPU Performance Group 12",
    },
    SensorLabel {
        key: "Tp3O",
        platform: "M3 Ultra",
        desc: "CPU Performance Bank Max 1",
    },
    SensorLabel {
        key: "Tp3P",
        platform: "M3 Ultra",
        desc: "CPU Performance Bank Max 1",
    },
    SensorLabel {
        key: "Tp3S",
        platform: "M3 Ultra",
        desc: "CPU Cluster Probe Max",
    },
    SensorLabel {
        key: "Tp3T",
        platform: "M3 Ultra",
        desc: "CPU Cluster Probe Max",
    },
    SensorLabel {
        key: "Tp3W",
        platform: "M3 Ultra",
        desc: "CPU Performance Bank Max 2",
    },
    SensorLabel {
        key: "Tp3X",
        platform: "M3 Ultra",
        desc: "CPU Performance Bank Max 2",
    },
    SensorLabel {
        key: "Ts0R",
        platform: "M3 Ultra",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0S",
        platform: "M3 Ultra",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0T",
        platform: "M3 Ultra",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0U",
        platform: "M3 Ultra",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ts0V",
        platform: "M3 Ultra",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ts0W",
        platform: "M3 Ultra",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Te0Q",
        platform: "M3",
        desc: "CPU Efficiency Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tf0D",
        platform: "M3",
        desc: "Fabric Block 0",
    },
    SensorLabel {
        key: "Tf1D",
        platform: "M3",
        desc: "Fabric Block 1",
    },
    SensorLabel {
        key: "Tf2D",
        platform: "M3",
        desc: "Fabric Block 2",
    },
    SensorLabel {
        key: "Tf3D",
        platform: "M3",
        desc: "Fabric Block 3",
    },
    SensorLabel {
        key: "Tf4D",
        platform: "M3",
        desc: "Fabric Block 4",
    },
    SensorLabel {
        key: "Tf9F",
        platform: "M3",
        desc: "GPU Fabric Aggregate",
    },
    SensorLabel {
        key: "TfA0",
        platform: "M3",
        desc: "GPU Fabric Aggregate Max",
    },
    SensorLabel {
        key: "Tg00",
        platform: "M3",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg01",
        platform: "M3",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg04",
        platform: "M3",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg05",
        platform: "M3",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg0C",
        platform: "M3",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0D",
        platform: "M3",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0K",
        platform: "M3",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0L",
        platform: "M3",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0u",
        platform: "M3",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg0U",
        platform: "M3",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0v",
        platform: "M3",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg0V",
        platform: "M3",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0y",
        platform: "M3",
        desc: "GPU 10",
    },
    SensorLabel {
        key: "Tg0z",
        platform: "M3",
        desc: "GPU 10",
    },
    SensorLabel {
        key: "Tg12",
        platform: "M3",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg13",
        platform: "M3",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg16",
        platform: "M3",
        desc: "GPU 12",
    },
    SensorLabel {
        key: "Tg17",
        platform: "M3",
        desc: "GPU 12",
    },
    SensorLabel {
        key: "Tg1A",
        platform: "M3",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tg1B",
        platform: "M3",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tg1E",
        platform: "M3",
        desc: "GPU 11",
    },
    SensorLabel {
        key: "Tg1F",
        platform: "M3",
        desc: "GPU 11",
    },
    SensorLabel {
        key: "Tg1k",
        platform: "M3",
        desc: "GPU 9",
    },
    SensorLabel {
        key: "Tg1l",
        platform: "M3",
        desc: "GPU 9",
    },
    SensorLabel {
        key: "Tg1s",
        platform: "M3",
        desc: "GPU 13",
    },
    SensorLabel {
        key: "Tg1t",
        platform: "M3",
        desc: "GPU 13",
    },
    SensorLabel {
        key: "Tg1x",
        platform: "M3",
        desc: "GPU 14",
    },
    SensorLabel {
        key: "Tg1y",
        platform: "M3",
        desc: "GPU 14",
    },
    SensorLabel {
        key: "Tg21",
        platform: "M3",
        desc: "GPU 15",
    },
    SensorLabel {
        key: "Tg22",
        platform: "M3",
        desc: "GPU 15",
    },
    SensorLabel {
        key: "Tg29",
        platform: "M3",
        desc: "GPU 16",
    },
    SensorLabel {
        key: "Tg2A",
        platform: "M3",
        desc: "GPU 16",
    },
    SensorLabel {
        key: "Tg2H",
        platform: "M3",
        desc: "GPU 17",
    },
    SensorLabel {
        key: "Tg2I",
        platform: "M3",
        desc: "GPU 17",
    },
    SensorLabel {
        key: "Tg33",
        platform: "M3",
        desc: "GPU 18",
    },
    SensorLabel {
        key: "Tg34",
        platform: "M3",
        desc: "GPU 18",
    },
    SensorLabel {
        key: "Tg3B",
        platform: "M3",
        desc: "GPU 19",
    },
    SensorLabel {
        key: "Tg3C",
        platform: "M3",
        desc: "GPU 19",
    },
    SensorLabel {
        key: "Tg3J",
        platform: "M3",
        desc: "GPU 20",
    },
    SensorLabel {
        key: "Tg3K",
        platform: "M3",
        desc: "GPU 20",
    },
    SensorLabel {
        key: "Tg3x",
        platform: "M3",
        desc: "GPU 21",
    },
    SensorLabel {
        key: "Tg3y",
        platform: "M3",
        desc: "GPU 21",
    },
    SensorLabel {
        key: "Ts00",
        platform: "M3",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts01",
        platform: "M3",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts02",
        platform: "M3",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts04",
        platform: "M3",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts05",
        platform: "M3",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts06",
        platform: "M3",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts0a",
        platform: "M3",
        desc: "SSD 7",
    },
    SensorLabel {
        key: "Ts0C",
        platform: "M3",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0D",
        platform: "M3",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0E",
        platform: "M3",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0h",
        platform: "M3",
        desc: "SSD 8",
    },
    SensorLabel {
        key: "Ts0i",
        platform: "M3",
        desc: "SSD 8",
    },
    SensorLabel {
        key: "Ts0K",
        platform: "M3",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0L",
        platform: "M3",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0M",
        platform: "M3",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0P",
        platform: "M3",
        desc: "SSD Controller 1",
    },
    SensorLabel {
        key: "Ts0Y",
        platform: "M3",
        desc: "SSD 7",
    },
    SensorLabel {
        key: "Ts0Z",
        platform: "M3",
        desc: "SSD 7",
    },
    SensorLabel {
        key: "Ts1P",
        platform: "M3",
        desc: "SSD Controller 2",
    },
    SensorLabel {
        key: "TSCP",
        platform: "M3",
        desc: "SoC Cooling Probe",
    },
    SensorLabel {
        key: "Tg0C",
        platform: "M4 Base",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg0d",
        platform: "M4 Base",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg0D",
        platform: "M4 Base",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg0e",
        platform: "M4 Base",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg0G",
        platform: "M4 Base",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0H",
        platform: "M4 Base",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0j",
        platform: "M4 Base",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tg0k",
        platform: "M4 Base",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tg0K",
        platform: "M4 Base",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0L",
        platform: "M4 Base",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0m",
        platform: "M4 Base",
        desc: "GPU 9",
    },
    SensorLabel {
        key: "Tg0n",
        platform: "M4 Base",
        desc: "GPU 9",
    },
    SensorLabel {
        key: "Tg0O",
        platform: "M4 Base",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0P",
        platform: "M4 Base",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0U",
        platform: "M4 Base",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0V",
        platform: "M4 Base",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0X",
        platform: "M4 Base",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg0Y",
        platform: "M4 Base",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M4 Base",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M4 Base",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M4 Base",
        desc: "CPU Performance Group 3",
    },
    SensorLabel {
        key: "Tp0d",
        platform: "M4 Base",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0e",
        platform: "M4 Base",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0f",
        platform: "M4 Base",
        desc: "CPU Performance Group 4",
    },
    SensorLabel {
        key: "Tp0U",
        platform: "M4 Base",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp0V",
        platform: "M4 Base",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp0W",
        platform: "M4 Base",
        desc: "CPU Performance Group 1",
    },
    SensorLabel {
        key: "Tp0X",
        platform: "M4 Base",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0Y",
        platform: "M4 Base",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tp0Z",
        platform: "M4 Base",
        desc: "CPU Performance Group 2",
    },
    SensorLabel {
        key: "Tg0d",
        platform: "M4 Max",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0e",
        platform: "M4 Max",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg0j",
        platform: "M4 Max",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg0k",
        platform: "M4 Max",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tg0K",
        platform: "M4 Max",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0L",
        platform: "M4 Max",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0X",
        platform: "M4 Max",
        desc: "GPU 15",
    },
    SensorLabel {
        key: "Tg0Y",
        platform: "M4 Max",
        desc: "GPU 16",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M4 Max",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M4 Max",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M4 Max",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp0d",
        platform: "M4 Max",
        desc: "CPU Performance Core 11",
    },
    SensorLabel {
        key: "Tp0e",
        platform: "M4 Max",
        desc: "CPU Performance Core 11",
    },
    SensorLabel {
        key: "Tp0f",
        platform: "M4 Max",
        desc: "CPU Performance Core 11",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M4 Max",
        desc: "CPU Performance Core 12",
    },
    SensorLabel {
        key: "Tp0i",
        platform: "M4 Max",
        desc: "CPU Performance Core 12",
    },
    SensorLabel {
        key: "Tp0k",
        platform: "M4 Max",
        desc: "CPU Performance Core 12",
    },
    SensorLabel {
        key: "Tp0S",
        platform: "M4 Max",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0T",
        platform: "M4 Max",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0U",
        platform: "M4 Max",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0W",
        platform: "M4 Max",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp0X",
        platform: "M4 Max",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp0Y",
        platform: "M4 Max",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp2I",
        platform: "M4 Max",
        desc: "CPU Performance Core 11",
    },
    SensorLabel {
        key: "Tp2J",
        platform: "M4 Max",
        desc: "CPU Performance Core 11",
    },
    SensorLabel {
        key: "Tp2K",
        platform: "M4 Max",
        desc: "CPU Performance Core 11",
    },
    SensorLabel {
        key: "Tp2L",
        platform: "M4 Max",
        desc: "CPU Performance Core 12",
    },
    SensorLabel {
        key: "Tp2M",
        platform: "M4 Max",
        desc: "CPU Performance Core 12",
    },
    SensorLabel {
        key: "Tp2N",
        platform: "M4 Max",
        desc: "CPU Performance Core 12",
    },
    SensorLabel {
        key: "Tg0d",
        platform: "M4 Pro",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0e",
        platform: "M4 Pro",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg0j",
        platform: "M4 Pro",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg0k",
        platform: "M4 Pro",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tg0K",
        platform: "M4 Pro",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0L",
        platform: "M4 Pro",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0X",
        platform: "M4 Pro",
        desc: "GPU 15",
    },
    SensorLabel {
        key: "Tg0Y",
        platform: "M4 Pro",
        desc: "GPU 16",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M4 Pro",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M4 Pro",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp0c",
        platform: "M4 Pro",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp0d",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 1",
    },
    SensorLabel {
        key: "Tp0e",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 1",
    },
    SensorLabel {
        key: "Tp0f",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 1",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 2",
    },
    SensorLabel {
        key: "Tp0i",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 2",
    },
    SensorLabel {
        key: "Tp0k",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 2",
    },
    SensorLabel {
        key: "Tp0S",
        platform: "M4 Pro",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0T",
        platform: "M4 Pro",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0U",
        platform: "M4 Pro",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp0W",
        platform: "M4 Pro",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp0X",
        platform: "M4 Pro",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp0Y",
        platform: "M4 Pro",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp2I",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 1",
    },
    SensorLabel {
        key: "Tp2J",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 1",
    },
    SensorLabel {
        key: "Tp2K",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 1",
    },
    SensorLabel {
        key: "Tp2L",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 2",
    },
    SensorLabel {
        key: "Tp2M",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 2",
    },
    SensorLabel {
        key: "Tp2N",
        platform: "M4 Pro",
        desc: "CPU Performance Fabric 2",
    },
    SensorLabel {
        key: "TPDG",
        platform: "M4 Pro",
        desc: "Power Delivery IC 27",
    },
    SensorLabel {
        key: "TRDA",
        platform: "M4 Pro",
        desc: "RF Delivery 21",
    },
    SensorLabel {
        key: "TRDB",
        platform: "M4 Pro",
        desc: "RF Delivery 22",
    },
    SensorLabel {
        key: "TRDC",
        platform: "M4 Pro",
        desc: "RF Delivery 23",
    },
    SensorLabel {
        key: "TRDD",
        platform: "M4 Pro",
        desc: "RF Delivery 24",
    },
    SensorLabel {
        key: "TRDE",
        platform: "M4 Pro",
        desc: "RF Delivery 25",
    },
    SensorLabel {
        key: "TRDG",
        platform: "M4 Pro",
        desc: "RF Delivery 26",
    },
    SensorLabel {
        key: "TSCE",
        platform: "M4 Pro",
        desc: "SoC Cooling Probe East",
    },
    SensorLabel {
        key: "TSCW",
        platform: "M4 Pro",
        desc: "SoC Cooling Probe West",
    },
    SensorLabel {
        key: "TTDA",
        platform: "M4 Pro",
        desc: "GPU Delivery 11",
    },
    SensorLabel {
        key: "TTDB",
        platform: "M4 Pro",
        desc: "GPU Delivery 12",
    },
    SensorLabel {
        key: "TTDC",
        platform: "M4 Pro",
        desc: "GPU Delivery 13",
    },
    SensorLabel {
        key: "TTDD",
        platform: "M4 Pro",
        desc: "GPU Delivery 14",
    },
    SensorLabel {
        key: "TTDE",
        platform: "M4 Pro",
        desc: "GPU Delivery 15",
    },
    SensorLabel {
        key: "TTDG",
        platform: "M4 Pro",
        desc: "GPU Delivery 16",
    },
    SensorLabel {
        key: "TTDX",
        platform: "M4 Pro",
        desc: "GPU Delivery Max",
    },
    SensorLabel {
        key: "TUVS",
        platform: "M4 Pro",
        desc: "Uncore Voltage S",
    },
    SensorLabel {
        key: "TVN0",
        platform: "M4 Pro",
        desc: "Voltage Probe 1",
    },
    SensorLabel {
        key: "Ta0p",
        platform: "M4",
        desc: "Ambient Proximity",
    },
    SensorLabel {
        key: "TaLR",
        platform: "M4",
        desc: "Airflow Left Rear",
    },
    SensorLabel {
        key: "Te04",
        platform: "M4",
        desc: "CPU Efficiency Core 1",
    },
    SensorLabel {
        key: "Te05",
        platform: "M4",
        desc: "CPU Efficiency Core 1",
    },
    SensorLabel {
        key: "Te06",
        platform: "M4",
        desc: "CPU Efficiency Core 1",
    },
    SensorLabel {
        key: "Te08",
        platform: "M4",
        desc: "CPU Efficiency Core 3",
    },
    SensorLabel {
        key: "Te09",
        platform: "M4",
        desc: "CPU Efficiency Core 3",
    },
    SensorLabel {
        key: "Te0A",
        platform: "M4",
        desc: "CPU Efficiency Core 3",
    },
    SensorLabel {
        key: "Te0G",
        platform: "M4",
        desc: "CPU Efficiency Core 4",
    },
    SensorLabel {
        key: "Te0H",
        platform: "M4",
        desc: "CPU Efficiency Core 4",
    },
    SensorLabel {
        key: "Te0I",
        platform: "M4",
        desc: "CPU Efficiency Core 4",
    },
    SensorLabel {
        key: "Te0R",
        platform: "M4",
        desc: "CPU Efficiency Core 2",
    },
    SensorLabel {
        key: "Te0S",
        platform: "M4",
        desc: "CPU Efficiency Core 2",
    },
    SensorLabel {
        key: "Te0T",
        platform: "M4",
        desc: "CPU Efficiency Core 2",
    },
    SensorLabel {
        key: "Te0U",
        platform: "M4",
        desc: "CPU Efficiency Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Te0V",
        platform: "M4",
        desc: "CPU Efficiency Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Te0W",
        platform: "M4",
        desc: "CPU Efficiency Cluster Aggregate 2",
    },
    SensorLabel {
        key: "Te0X",
        platform: "M4",
        desc: "CPU Efficiency Cluster Aggregate 2",
    },
    SensorLabel {
        key: "Tex0",
        platform: "M4",
        desc: "CPU Efficiency Cluster Die 1",
    },
    SensorLabel {
        key: "Tex1",
        platform: "M4",
        desc: "CPU Efficiency Cluster Die 1",
    },
    SensorLabel {
        key: "Tex2",
        platform: "M4",
        desc: "CPU Efficiency Cluster Die 2",
    },
    SensorLabel {
        key: "Tex3",
        platform: "M4",
        desc: "CPU Efficiency Cluster Die 2",
    },
    SensorLabel {
        key: "TF2S",
        platform: "M4",
        desc: "Fabric Sensor 2",
    },
    SensorLabel {
        key: "TfC0",
        platform: "M4",
        desc: "GPU Fabric 1",
    },
    SensorLabel {
        key: "TfC1",
        platform: "M4",
        desc: "GPU Fabric 2",
    },
    SensorLabel {
        key: "TfC2",
        platform: "M4",
        desc: "GPU Fabric 3",
    },
    SensorLabel {
        key: "TfC3",
        platform: "M4",
        desc: "GPU Fabric 4",
    },
    SensorLabel {
        key: "TfC4",
        platform: "M4",
        desc: "GPU Fabric 5",
    },
    SensorLabel {
        key: "Tg04",
        platform: "M4",
        desc: "GPU 11",
    },
    SensorLabel {
        key: "Tg05",
        platform: "M4",
        desc: "GPU 12",
    },
    SensorLabel {
        key: "Tg0R",
        platform: "M4",
        desc: "GPU 13",
    },
    SensorLabel {
        key: "Tg0S",
        platform: "M4",
        desc: "GPU 14",
    },
    SensorLabel {
        key: "Tg0y",
        platform: "M4",
        desc: "GPU 17",
    },
    SensorLabel {
        key: "Tg0z",
        platform: "M4",
        desc: "GPU 18",
    },
    SensorLabel {
        key: "Tg1c",
        platform: "M4",
        desc: "GPU 23",
    },
    SensorLabel {
        key: "Tg1d",
        platform: "M4",
        desc: "GPU 24",
    },
    SensorLabel {
        key: "Tg1E",
        platform: "M4",
        desc: "GPU 19",
    },
    SensorLabel {
        key: "Tg1F",
        platform: "M4",
        desc: "GPU 20",
    },
    SensorLabel {
        key: "Tg1k",
        platform: "M4",
        desc: "GPU 25",
    },
    SensorLabel {
        key: "Tg1l",
        platform: "M4",
        desc: "GPU 26",
    },
    SensorLabel {
        key: "Tg1U",
        platform: "M4",
        desc: "GPU 21",
    },
    SensorLabel {
        key: "Tg1V",
        platform: "M4",
        desc: "GPU 22",
    },
    SensorLabel {
        key: "Tg21",
        platform: "M4",
        desc: "GPU 27",
    },
    SensorLabel {
        key: "Tg22",
        platform: "M4",
        desc: "GPU 27",
    },
    SensorLabel {
        key: "Tg2f",
        platform: "M4",
        desc: "GPU 31",
    },
    SensorLabel {
        key: "Tg2g",
        platform: "M4",
        desc: "GPU 31",
    },
    SensorLabel {
        key: "Tg2H",
        platform: "M4",
        desc: "GPU 28",
    },
    SensorLabel {
        key: "Tg2I",
        platform: "M4",
        desc: "GPU 28",
    },
    SensorLabel {
        key: "Tg2n",
        platform: "M4",
        desc: "GPU 32",
    },
    SensorLabel {
        key: "Tg2o",
        platform: "M4",
        desc: "GPU 32",
    },
    SensorLabel {
        key: "Tg2P",
        platform: "M4",
        desc: "GPU 29",
    },
    SensorLabel {
        key: "Tg2Q",
        platform: "M4",
        desc: "GPU 29",
    },
    SensorLabel {
        key: "Tg2X",
        platform: "M4",
        desc: "GPU 30",
    },
    SensorLabel {
        key: "Tg2Y",
        platform: "M4",
        desc: "GPU 30",
    },
    SensorLabel {
        key: "Tg33",
        platform: "M4",
        desc: "GPU 33",
    },
    SensorLabel {
        key: "Tg34",
        platform: "M4",
        desc: "GPU 33",
    },
    SensorLabel {
        key: "Tg3a",
        platform: "M4",
        desc: "GPU 35",
    },
    SensorLabel {
        key: "Tg3h",
        platform: "M4",
        desc: "GPU 36",
    },
    SensorLabel {
        key: "Tg3i",
        platform: "M4",
        desc: "GPU 36",
    },
    SensorLabel {
        key: "Tg3J",
        platform: "M4",
        desc: "GPU 34",
    },
    SensorLabel {
        key: "Tg3K",
        platform: "M4",
        desc: "GPU 34",
    },
    SensorLabel {
        key: "Tg3p",
        platform: "M4",
        desc: "GPU 37",
    },
    SensorLabel {
        key: "Tg3q",
        platform: "M4",
        desc: "GPU 37",
    },
    SensorLabel {
        key: "Tg3Z",
        platform: "M4",
        desc: "GPU 35",
    },
    SensorLabel {
        key: "TH0p",
        platform: "M4",
        desc: "Flash/SSD Proximity",
    },
    SensorLabel {
        key: "Tm0B",
        platform: "M4",
        desc: "Memory B",
    },
    SensorLabel {
        key: "Tm0p",
        platform: "M4",
        desc: "Memory 1",
    },
    SensorLabel {
        key: "Tm1p",
        platform: "M4",
        desc: "Memory 2",
    },
    SensorLabel {
        key: "Tm2p",
        platform: "M4",
        desc: "Memory 3",
    },
    SensorLabel {
        key: "Tp00",
        platform: "M4",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp01",
        platform: "M4",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp02",
        platform: "M4",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp04",
        platform: "M4",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp05",
        platform: "M4",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp06",
        platform: "M4",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp08",
        platform: "M4",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp09",
        platform: "M4",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp0A",
        platform: "M4",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "M4",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp0D",
        platform: "M4",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp0E",
        platform: "M4",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp0G",
        platform: "M4",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp0H",
        platform: "M4",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp0I",
        platform: "M4",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp0K",
        platform: "M4",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0l",
        platform: "M4",
        desc: "CPU Performance Fabric 3",
    },
    SensorLabel {
        key: "Tp0L",
        platform: "M4",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0m",
        platform: "M4",
        desc: "CPU Performance Fabric 3",
    },
    SensorLabel {
        key: "Tp0M",
        platform: "M4",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp0n",
        platform: "M4",
        desc: "CPU Performance Fabric 3",
    },
    SensorLabel {
        key: "Tp0o",
        platform: "M4",
        desc: "CPU Performance Fabric 4",
    },
    SensorLabel {
        key: "Tp0O",
        platform: "M4",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0P",
        platform: "M4",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0q",
        platform: "M4",
        desc: "CPU Performance Fabric 4",
    },
    SensorLabel {
        key: "Tp0Q",
        platform: "M4",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp0t",
        platform: "M4",
        desc: "CPU Performance Fabric 4",
    },
    SensorLabel {
        key: "Tp0u",
        platform: "M4",
        desc: "CPU Performance Fabric 5",
    },
    SensorLabel {
        key: "Tp0v",
        platform: "M4",
        desc: "CPU Performance Fabric 5",
    },
    SensorLabel {
        key: "Tp0w",
        platform: "M4",
        desc: "CPU Performance Fabric 5",
    },
    SensorLabel {
        key: "Tp1A",
        platform: "M4",
        desc: "CPU Performance Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tp1B",
        platform: "M4",
        desc: "CPU Performance Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tp1C",
        platform: "M4",
        desc: "CPU Performance Cluster Aggregate 1",
    },
    SensorLabel {
        key: "Tp1E",
        platform: "M4",
        desc: "CPU Performance Cluster Aggregate 2",
    },
    SensorLabel {
        key: "Tp1F",
        platform: "M4",
        desc: "CPU Performance Cluster Aggregate 2",
    },
    SensorLabel {
        key: "Tp1G",
        platform: "M4",
        desc: "CPU Performance Cluster Aggregate 2",
    },
    SensorLabel {
        key: "Tp1i",
        platform: "M4",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp1j",
        platform: "M4",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp1k",
        platform: "M4",
        desc: "CPU Performance Core 1",
    },
    SensorLabel {
        key: "Tp1m",
        platform: "M4",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp1n",
        platform: "M4",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp1o",
        platform: "M4",
        desc: "CPU Performance Core 2",
    },
    SensorLabel {
        key: "Tp1q",
        platform: "M4",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp1Q",
        platform: "M4",
        desc: "CPU Performance Cluster Aggregate 3",
    },
    SensorLabel {
        key: "Tp1R",
        platform: "M4",
        desc: "CPU Performance Cluster Aggregate 3",
    },
    SensorLabel {
        key: "Tp1S",
        platform: "M4",
        desc: "CPU Performance Cluster Aggregate 3",
    },
    SensorLabel {
        key: "Tp1t",
        platform: "M4",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp1u",
        platform: "M4",
        desc: "CPU Performance Core 3",
    },
    SensorLabel {
        key: "Tp1v",
        platform: "M4",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp1w",
        platform: "M4",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp1x",
        platform: "M4",
        desc: "CPU Performance Core 4",
    },
    SensorLabel {
        key: "Tp1y",
        platform: "M4",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp1z",
        platform: "M4",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp20",
        platform: "M4",
        desc: "CPU Performance Core 5",
    },
    SensorLabel {
        key: "Tp21",
        platform: "M4",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp22",
        platform: "M4",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp23",
        platform: "M4",
        desc: "CPU Performance Core 6",
    },
    SensorLabel {
        key: "Tp24",
        platform: "M4",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp25",
        platform: "M4",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp26",
        platform: "M4",
        desc: "CPU Performance Core 7",
    },
    SensorLabel {
        key: "Tp27",
        platform: "M4",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp28",
        platform: "M4",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp29",
        platform: "M4",
        desc: "CPU Performance Core 8",
    },
    SensorLabel {
        key: "Tp2A",
        platform: "M4",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp2B",
        platform: "M4",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp2C",
        platform: "M4",
        desc: "CPU Performance Core 9",
    },
    SensorLabel {
        key: "Tp2D",
        platform: "M4",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp2E",
        platform: "M4",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp2G",
        platform: "M4",
        desc: "CPU Performance Core 10",
    },
    SensorLabel {
        key: "Tp2O",
        platform: "M4",
        desc: "CPU Performance Fabric 3",
    },
    SensorLabel {
        key: "Tp2Q",
        platform: "M4",
        desc: "CPU Performance Fabric 3",
    },
    SensorLabel {
        key: "Tp2R",
        platform: "M4",
        desc: "CPU Performance Fabric 3",
    },
    SensorLabel {
        key: "Tp2S",
        platform: "M4",
        desc: "CPU Performance Fabric 4",
    },
    SensorLabel {
        key: "Tp2T",
        platform: "M4",
        desc: "CPU Performance Fabric 4",
    },
    SensorLabel {
        key: "Tp2U",
        platform: "M4",
        desc: "CPU Performance Fabric 4",
    },
    SensorLabel {
        key: "Tp2V",
        platform: "M4",
        desc: "CPU Performance Fabric 5",
    },
    SensorLabel {
        key: "Tp2W",
        platform: "M4",
        desc: "CPU Performance Fabric 5",
    },
    SensorLabel {
        key: "Tp2X",
        platform: "M4",
        desc: "CPU Performance Fabric 5",
    },
    SensorLabel {
        key: "Tp3O",
        platform: "M4",
        desc: "CPU Performance Cluster 1",
    },
    SensorLabel {
        key: "Tp3P",
        platform: "M4",
        desc: "CPU Performance Cluster 1",
    },
    SensorLabel {
        key: "Tp3S",
        platform: "M4",
        desc: "CPU Performance Cluster 3",
    },
    SensorLabel {
        key: "Tp3T",
        platform: "M4",
        desc: "CPU Performance Cluster 3",
    },
    SensorLabel {
        key: "Tp3W",
        platform: "M4",
        desc: "CPU Performance Cluster 2",
    },
    SensorLabel {
        key: "Tp3X",
        platform: "M4",
        desc: "CPU Performance Cluster 2",
    },
    SensorLabel {
        key: "TPH3",
        platform: "M4",
        desc: "Power Heatsink 3",
    },
    SensorLabel {
        key: "Tpx0",
        platform: "M4",
        desc: "CPU Performance Cluster 1 Die",
    },
    SensorLabel {
        key: "Tpx1",
        platform: "M4",
        desc: "CPU Performance Cluster 1 Die",
    },
    SensorLabel {
        key: "Tpx2",
        platform: "M4",
        desc: "CPU Performance Cluster 2 Die",
    },
    SensorLabel {
        key: "Tpx3",
        platform: "M4",
        desc: "CPU Performance Cluster 2 Die",
    },
    SensorLabel {
        key: "Tpx4",
        platform: "M4",
        desc: "CPU Performance Cluster 3 Die",
    },
    SensorLabel {
        key: "Tpx5",
        platform: "M4",
        desc: "CPU Performance Cluster 3 Die",
    },
    SensorLabel {
        key: "Tpx8",
        platform: "M4",
        desc: "CPU Performance Cluster 1 Die",
    },
    SensorLabel {
        key: "Tpx9",
        platform: "M4",
        desc: "CPU Performance Cluster 1 Die",
    },
    SensorLabel {
        key: "TpxA",
        platform: "M4",
        desc: "CPU Performance Cluster 2 Die",
    },
    SensorLabel {
        key: "TpxB",
        platform: "M4",
        desc: "CPU Performance Cluster 2 Die",
    },
    SensorLabel {
        key: "TpxC",
        platform: "M4",
        desc: "CPU Performance Cluster 3 Die",
    },
    SensorLabel {
        key: "TpxD",
        platform: "M4",
        desc: "CPU Performance Cluster 3 Die",
    },
    SensorLabel {
        key: "Ts00",
        platform: "M4",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts01",
        platform: "M4",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts02",
        platform: "M4",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts04",
        platform: "M4",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts05",
        platform: "M4",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts06",
        platform: "M4",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts08",
        platform: "M4",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts09",
        platform: "M4",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0A",
        platform: "M4",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0C",
        platform: "M4",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0d",
        platform: "M4",
        desc: "SSD 10",
    },
    SensorLabel {
        key: "Ts0D",
        platform: "M4",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0e",
        platform: "M4",
        desc: "SSD 10",
    },
    SensorLabel {
        key: "Ts0E",
        platform: "M4",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0f",
        platform: "M4",
        desc: "SSD 10",
    },
    SensorLabel {
        key: "Ts0g",
        platform: "M4",
        desc: "SSD 11",
    },
    SensorLabel {
        key: "Ts0G",
        platform: "M4",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0h",
        platform: "M4",
        desc: "SSD 11",
    },
    SensorLabel {
        key: "Ts0H",
        platform: "M4",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0i",
        platform: "M4",
        desc: "SSD 11",
    },
    SensorLabel {
        key: "Ts0I",
        platform: "M4",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0K",
        platform: "M4",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ts0L",
        platform: "M4",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ts0M",
        platform: "M4",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ts0O",
        platform: "M4",
        desc: "SSD 7",
    },
    SensorLabel {
        key: "Ts0P",
        platform: "M4",
        desc: "SSD Controller 1",
    },
    SensorLabel {
        key: "TS0p",
        platform: "M4",
        desc: "SSD Proximity 1",
    },
    SensorLabel {
        key: "Ts0Q",
        platform: "M4",
        desc: "SSD 7",
    },
    SensorLabel {
        key: "Ts0R",
        platform: "M4",
        desc: "SSD 7",
    },
    SensorLabel {
        key: "Ts0S",
        platform: "M4",
        desc: "SSD 8",
    },
    SensorLabel {
        key: "Ts0T",
        platform: "M4",
        desc: "SSD 8",
    },
    SensorLabel {
        key: "Ts0U",
        platform: "M4",
        desc: "SSD 8",
    },
    SensorLabel {
        key: "Ts0V",
        platform: "M4",
        desc: "SSD 9",
    },
    SensorLabel {
        key: "Ts0W",
        platform: "M4",
        desc: "SSD 9",
    },
    SensorLabel {
        key: "Ts0X",
        platform: "M4",
        desc: "SSD 9",
    },
    SensorLabel {
        key: "Ts1P",
        platform: "M4",
        desc: "SSD Controller 2",
    },
    SensorLabel {
        key: "TSCP",
        platform: "M4",
        desc: "SoC Cooling Probe",
    },
    SensorLabel {
        key: "TsOP",
        platform: "M4",
        desc: "SSD Controller 3",
    },
    SensorLabel {
        key: "Tsx0",
        platform: "M4",
        desc: "SSD Aggregate",
    },
    SensorLabel {
        key: "Tsx1",
        platform: "M4",
        desc: "SSD Aggregate",
    },
    SensorLabel {
        key: "TUD0",
        platform: "M4",
        desc: "Uncore Die 1",
    },
    SensorLabel {
        key: "TUD1",
        platform: "M4",
        desc: "Uncore Die 2",
    },
    SensorLabel {
        key: "TUD2",
        platform: "M4",
        desc: "Uncore Die 3",
    },
    SensorLabel {
        key: "TUD3",
        platform: "M4",
        desc: "Uncore Die 4",
    },
    SensorLabel {
        key: "TUD4",
        platform: "M4",
        desc: "Uncore Die 5",
    },
    SensorLabel {
        key: "TUD5",
        platform: "M4",
        desc: "Uncore Die 6",
    },
    SensorLabel {
        key: "TUD6",
        platform: "M4",
        desc: "Uncore Die 7",
    },
    SensorLabel {
        key: "TUD7",
        platform: "M4",
        desc: "Uncore Die 8",
    },
    SensorLabel {
        key: "TUD8",
        platform: "M4",
        desc: "Uncore Die 9",
    },
    SensorLabel {
        key: "TUD9",
        platform: "M4",
        desc: "Uncore Die 10",
    },
    SensorLabel {
        key: "TUDa",
        platform: "M4",
        desc: "Uncore Die 11",
    },
    SensorLabel {
        key: "TUDb",
        platform: "M4",
        desc: "Uncore Die 12",
    },
    SensorLabel {
        key: "TUDc",
        platform: "M4",
        desc: "Uncore Die 13",
    },
    SensorLabel {
        key: "TUDd",
        platform: "M4",
        desc: "Uncore Die 14",
    },
    SensorLabel {
        key: "TUDe",
        platform: "M4",
        desc: "Uncore Die 15",
    },
    SensorLabel {
        key: "TUDf",
        platform: "M4",
        desc: "Uncore Die 16",
    },
    SensorLabel {
        key: "TUDX",
        platform: "M4",
        desc: "Uncore Die Max",
    },
    SensorLabel {
        key: "TUVR",
        platform: "M4",
        desc: "Uncore Voltage Regulator",
    },
    SensorLabel {
        key: "TaLR",
        platform: "M5 Base",
        desc: "Airflow Left Rear",
    },
    SensorLabel {
        key: "Te04",
        platform: "M5 Base",
        desc: "CPU Efficiency Core 1",
    },
    SensorLabel {
        key: "Te08",
        platform: "M5 Base",
        desc: "CPU Efficiency Core 2",
    },
    SensorLabel {
        key: "Te0C",
        platform: "M5 Base",
        desc: "CPU Efficiency Core 3",
    },
    SensorLabel {
        key: "Te0R",
        platform: "M5 Base",
        desc: "CPU Efficiency Core 4",
    },
    SensorLabel {
        key: "Tg04",
        platform: "M5 Base",
        desc: "GPU 85",
    },
    SensorLabel {
        key: "Tg0G",
        platform: "M5 Base",
        desc: "GPU 86",
    },
    SensorLabel {
        key: "Tg0K",
        platform: "M5 Base",
        desc: "GPU 87",
    },
    SensorLabel {
        key: "Tg0m",
        platform: "M5 Base",
        desc: "GPU 88",
    },
    SensorLabel {
        key: "Tg0p",
        platform: "M5 Base",
        desc: "GPU 89",
    },
    SensorLabel {
        key: "Tg1A",
        platform: "M5 Base",
        desc: "GPU 90",
    },
    SensorLabel {
        key: "Tg1g",
        platform: "M5 Base",
        desc: "GPU 91",
    },
    SensorLabel {
        key: "Tg1s",
        platform: "M5 Base",
        desc: "GPU 92",
    },
    SensorLabel {
        key: "Tm0B",
        platform: "M5 Base",
        desc: "Memory B",
    },
    SensorLabel {
        key: "Tp00",
        platform: "M5 Base",
        desc: "CPU Super Core 1",
    },
    SensorLabel {
        key: "Tp04",
        platform: "M5 Base",
        desc: "CPU Super Core 2",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M5 Base",
        desc: "CPU Probe 4",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "M5 Base",
        desc: "CPU Super Core 3",
    },
    SensorLabel {
        key: "Tp0G",
        platform: "M5 Base",
        desc: "CPU Super Core 4",
    },
    SensorLabel {
        key: "Tp0O",
        platform: "M5 Base",
        desc: "CPU Probe 1",
    },
    SensorLabel {
        key: "Tp0p",
        platform: "M5 Base",
        desc: "CPU Probe 5",
    },
    SensorLabel {
        key: "Tp0R",
        platform: "M5 Base",
        desc: "CPU Probe 2",
    },
    SensorLabel {
        key: "Tp0u",
        platform: "M5 Base",
        desc: "CPU Probe 6",
    },
    SensorLabel {
        key: "Tp0X",
        platform: "M5 Base",
        desc: "CPU Probe 3",
    },
    SensorLabel {
        key: "Tp0y",
        platform: "M5 Base",
        desc: "CPU Probe 7",
    },
    SensorLabel {
        key: "Tp12",
        platform: "M5 Base",
        desc: "CPU Probe 8",
    },
    SensorLabel {
        key: "Tp16",
        platform: "M5 Base",
        desc: "CPU Probe 9",
    },
    SensorLabel {
        key: "Tp1E",
        platform: "M5 Base",
        desc: "CPU Probe 10",
    },
    SensorLabel {
        key: "Ts0G",
        platform: "M5 Base",
        desc: "SSD 13",
    },
    SensorLabel {
        key: "TsOP",
        platform: "M5 Base",
        desc: "SSD Controller 3",
    },
    SensorLabel {
        key: "TVAC",
        platform: "M5 Base",
        desc: "Virtual Ambient C",
    },
    SensorLabel {
        key: "TVAO",
        platform: "M5 Base",
        desc: "Virtual Ambient O",
    },
    SensorLabel {
        key: "TVG0",
        platform: "M5 Base",
        desc: "Virtual Sensor G0",
    },
    SensorLabel {
        key: "TVNS",
        platform: "M5 Base",
        desc: "Voltage Probe Summary",
    },
    SensorLabel {
        key: "Tm00",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 1",
    },
    SensorLabel {
        key: "Tm04",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 2",
    },
    SensorLabel {
        key: "Tm08",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 3",
    },
    SensorLabel {
        key: "Tm0a",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 11",
    },
    SensorLabel {
        key: "Tm0C",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 4",
    },
    SensorLabel {
        key: "Tm0d",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 12",
    },
    SensorLabel {
        key: "Tm0g",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 13",
    },
    SensorLabel {
        key: "Tm0G",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 5",
    },
    SensorLabel {
        key: "Tm0j",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 14",
    },
    SensorLabel {
        key: "Tm0K",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 6",
    },
    SensorLabel {
        key: "Tm0m",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 15",
    },
    SensorLabel {
        key: "Tm0O",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 7",
    },
    SensorLabel {
        key: "Tm0p",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 16",
    },
    SensorLabel {
        key: "Tm0R",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 8",
    },
    SensorLabel {
        key: "Tm0u",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 17",
    },
    SensorLabel {
        key: "Tm0U",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 9",
    },
    SensorLabel {
        key: "Tm0X",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 10",
    },
    SensorLabel {
        key: "Tm1c",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 5",
    },
    SensorLabel {
        key: "Tm1E",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 18",
    },
    SensorLabel {
        key: "Tm1g",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 6",
    },
    SensorLabel {
        key: "Tm1I",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1 Probe 19",
    },
    SensorLabel {
        key: "Tm1k",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 7",
    },
    SensorLabel {
        key: "Tm1M",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 1",
    },
    SensorLabel {
        key: "Tm1o",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 8",
    },
    SensorLabel {
        key: "Tm1Q",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 2",
    },
    SensorLabel {
        key: "Tm1s",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 9",
    },
    SensorLabel {
        key: "Tm1U",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 3",
    },
    SensorLabel {
        key: "Tm1x",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 10",
    },
    SensorLabel {
        key: "Tm1Y",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 4",
    },
    SensorLabel {
        key: "Tm21",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 11",
    },
    SensorLabel {
        key: "Tm25",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 12",
    },
    SensorLabel {
        key: "Tm29",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 13",
    },
    SensorLabel {
        key: "Tm2D",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 14",
    },
    SensorLabel {
        key: "Tm2H",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 15",
    },
    SensorLabel {
        key: "Tm2j",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 18",
    },
    SensorLabel {
        key: "Tm2L",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 16",
    },
    SensorLabel {
        key: "Tm2n",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 19",
    },
    SensorLabel {
        key: "Tm2P",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2 Probe 17",
    },
    SensorLabel {
        key: "Tp00",
        platform: "M5 Max",
        desc: "CPU Super Core 1 Probe 1",
    },
    SensorLabel {
        key: "Tp04",
        platform: "M5 Max",
        desc: "CPU Super Core 1 Probe 2",
    },
    SensorLabel {
        key: "Tp08",
        platform: "M5 Max",
        desc: "CPU Super Core 1 Probe 3",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M5 Max",
        desc: "CPU Super Core 4 Probe 2",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "M5 Max",
        desc: "CPU Super Core 2 Probe 1",
    },
    SensorLabel {
        key: "Tp0d",
        platform: "M5 Max",
        desc: "CPU Super Core 4 Probe 3",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M5 Max",
        desc: "CPU Super Core 5 Probe 1",
    },
    SensorLabel {
        key: "Tp0G",
        platform: "M5 Max",
        desc: "CPU Super Core 2 Probe 2",
    },
    SensorLabel {
        key: "Tp0j",
        platform: "M5 Max",
        desc: "CPU Super Core 5 Probe 2",
    },
    SensorLabel {
        key: "Tp0K",
        platform: "M5 Max",
        desc: "CPU Super Core 2 Probe 3",
    },
    SensorLabel {
        key: "Tp0m",
        platform: "M5 Max",
        desc: "CPU Super Core 5 Probe 3",
    },
    SensorLabel {
        key: "Tp0O",
        platform: "M5 Max",
        desc: "CPU Super Core 3 Probe 1",
    },
    SensorLabel {
        key: "Tp0p",
        platform: "M5 Max",
        desc: "CPU Super Core 6 Probe 1",
    },
    SensorLabel {
        key: "Tp0R",
        platform: "M5 Max",
        desc: "CPU Super Core 3 Probe 2",
    },
    SensorLabel {
        key: "Tp0u",
        platform: "M5 Max",
        desc: "CPU Super Core 6 Probe 2",
    },
    SensorLabel {
        key: "Tp0U",
        platform: "M5 Max",
        desc: "CPU Super Core 3 Probe 3",
    },
    SensorLabel {
        key: "Tp0X",
        platform: "M5 Max",
        desc: "CPU Super Core 4 Probe 1",
    },
    SensorLabel {
        key: "Tp0y",
        platform: "M5 Max",
        desc: "CPU Super Core 6 Probe 3",
    },
    SensorLabel {
        key: "Tp1E",
        platform: "M5 Max",
        desc: "CPU Performance Cluster Aggregate",
    },
    SensorLabel {
        key: "Tp1g",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 4",
    },
    SensorLabel {
        key: "Tp1I",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 1",
    },
    SensorLabel {
        key: "Tp1Q",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 2",
    },
    SensorLabel {
        key: "Tp1U",
        platform: "M5 Max",
        desc: "CPU Performance Cluster 3",
    },
    SensorLabel {
        key: "Ts0O",
        platform: "M5 Max",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Tm00",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 1",
    },
    SensorLabel {
        key: "Tm04",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 2",
    },
    SensorLabel {
        key: "Tm08",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 3",
    },
    SensorLabel {
        key: "Tm0a",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 11",
    },
    SensorLabel {
        key: "Tm0C",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 4",
    },
    SensorLabel {
        key: "Tm0d",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 12",
    },
    SensorLabel {
        key: "Tm0g",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 13",
    },
    SensorLabel {
        key: "Tm0G",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 5",
    },
    SensorLabel {
        key: "Tm0j",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 14",
    },
    SensorLabel {
        key: "Tm0K",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 6",
    },
    SensorLabel {
        key: "Tm0m",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 15",
    },
    SensorLabel {
        key: "Tm0O",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 7",
    },
    SensorLabel {
        key: "Tm0p",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 16",
    },
    SensorLabel {
        key: "Tm0R",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 8",
    },
    SensorLabel {
        key: "Tm0u",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 17",
    },
    SensorLabel {
        key: "Tm0U",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 9",
    },
    SensorLabel {
        key: "Tm0X",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 10",
    },
    SensorLabel {
        key: "Tm1c",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 5",
    },
    SensorLabel {
        key: "Tm1E",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 18",
    },
    SensorLabel {
        key: "Tm1g",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 6",
    },
    SensorLabel {
        key: "Tm1I",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1 Probe 19",
    },
    SensorLabel {
        key: "Tm1k",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 7",
    },
    SensorLabel {
        key: "Tm1M",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 1",
    },
    SensorLabel {
        key: "Tm1o",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 8",
    },
    SensorLabel {
        key: "Tm1Q",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 2",
    },
    SensorLabel {
        key: "Tm1s",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 9",
    },
    SensorLabel {
        key: "Tm1U",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 3",
    },
    SensorLabel {
        key: "Tm1x",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 10",
    },
    SensorLabel {
        key: "Tm1Y",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 4",
    },
    SensorLabel {
        key: "Tm21",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 11",
    },
    SensorLabel {
        key: "Tm25",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 12",
    },
    SensorLabel {
        key: "Tm29",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 13",
    },
    SensorLabel {
        key: "Tm2D",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 14",
    },
    SensorLabel {
        key: "Tm2H",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 15",
    },
    SensorLabel {
        key: "Tm2j",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 18",
    },
    SensorLabel {
        key: "Tm2L",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 16",
    },
    SensorLabel {
        key: "Tm2n",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 19",
    },
    SensorLabel {
        key: "Tm2P",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2 Probe 17",
    },
    SensorLabel {
        key: "Tp00",
        platform: "M5 Pro",
        desc: "CPU Super Core 1 Probe 1",
    },
    SensorLabel {
        key: "Tp04",
        platform: "M5 Pro",
        desc: "CPU Super Core 1 Probe 2",
    },
    SensorLabel {
        key: "Tp08",
        platform: "M5 Pro",
        desc: "CPU Super Core 1 Probe 3",
    },
    SensorLabel {
        key: "Tp0a",
        platform: "M5 Pro",
        desc: "CPU Super Core 4 Probe 2",
    },
    SensorLabel {
        key: "Tp0C",
        platform: "M5 Pro",
        desc: "CPU Super Core 2 Probe 1",
    },
    SensorLabel {
        key: "Tp0d",
        platform: "M5 Pro",
        desc: "CPU Super Core 4 Probe 3",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M5 Pro",
        desc: "CPU Super Core 5 Probe 1",
    },
    SensorLabel {
        key: "Tp0G",
        platform: "M5 Pro",
        desc: "CPU Super Core 2 Probe 2",
    },
    SensorLabel {
        key: "Tp0j",
        platform: "M5 Pro",
        desc: "CPU Super Core 5 Probe 2",
    },
    SensorLabel {
        key: "Tp0K",
        platform: "M5 Pro",
        desc: "CPU Super Core 2 Probe 3",
    },
    SensorLabel {
        key: "Tp0m",
        platform: "M5 Pro",
        desc: "CPU Super Core 5 Probe 3",
    },
    SensorLabel {
        key: "Tp0O",
        platform: "M5 Pro",
        desc: "CPU Super Core 3 Probe 1",
    },
    SensorLabel {
        key: "Tp0p",
        platform: "M5 Pro",
        desc: "CPU Super Core 6 Probe 1",
    },
    SensorLabel {
        key: "Tp0R",
        platform: "M5 Pro",
        desc: "CPU Super Core 3 Probe 2",
    },
    SensorLabel {
        key: "Tp0u",
        platform: "M5 Pro",
        desc: "CPU Super Core 6 Probe 2",
    },
    SensorLabel {
        key: "Tp0U",
        platform: "M5 Pro",
        desc: "CPU Super Core 3 Probe 3",
    },
    SensorLabel {
        key: "Tp0X",
        platform: "M5 Pro",
        desc: "CPU Super Core 4 Probe 1",
    },
    SensorLabel {
        key: "Tp0y",
        platform: "M5 Pro",
        desc: "CPU Super Core 6 Probe 3",
    },
    SensorLabel {
        key: "Tp1E",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster Aggregate",
    },
    SensorLabel {
        key: "Tp1g",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 4",
    },
    SensorLabel {
        key: "Tp1I",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 1",
    },
    SensorLabel {
        key: "Tp1Q",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 2",
    },
    SensorLabel {
        key: "Tp1U",
        platform: "M5 Pro",
        desc: "CPU Performance Cluster 3",
    },
    SensorLabel {
        key: "Ts0O",
        platform: "M5 Pro",
        desc: "SSD 6",
    },
    SensorLabel {
        key: "Ta00",
        platform: "M5",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta04",
        platform: "M5",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta08",
        platform: "M5",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0K",
        platform: "M5",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0O",
        platform: "M5",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0R",
        platform: "M5",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Tf04",
        platform: "M5",
        desc: "Fabric Block 0",
    },
    SensorLabel {
        key: "Tf06",
        platform: "M5",
        desc: "Fabric Block 0 Max",
    },
    SensorLabel {
        key: "Tf08",
        platform: "M5",
        desc: "Fabric Block 0 Probe 1",
    },
    SensorLabel {
        key: "Tf09",
        platform: "M5",
        desc: "Fabric Block 0 Probe 2",
    },
    SensorLabel {
        key: "Tf0A",
        platform: "M5",
        desc: "Fabric Block 0 Probe 3",
    },
    SensorLabel {
        key: "Tf0B",
        platform: "M5",
        desc: "Fabric Block 0 Probe 4",
    },
    SensorLabel {
        key: "Tf14",
        platform: "M5",
        desc: "Fabric Block 1",
    },
    SensorLabel {
        key: "Tf16",
        platform: "M5",
        desc: "Fabric Block 1 Max",
    },
    SensorLabel {
        key: "Tf18",
        platform: "M5",
        desc: "Fabric Block 1 Probe 1",
    },
    SensorLabel {
        key: "Tf19",
        platform: "M5",
        desc: "Fabric Block 1 Probe 2",
    },
    SensorLabel {
        key: "Tf1A",
        platform: "M5",
        desc: "Fabric Block 1 Probe 3",
    },
    SensorLabel {
        key: "Tf1B",
        platform: "M5",
        desc: "Fabric Block 1 Probe 4",
    },
    SensorLabel {
        key: "TF2S",
        platform: "M5",
        desc: "Fabric Sensor 2",
    },
    SensorLabel {
        key: "TfC0",
        platform: "M5",
        desc: "GPU Fabric 1",
    },
    SensorLabel {
        key: "TfC1",
        platform: "M5",
        desc: "GPU Fabric 2",
    },
    SensorLabel {
        key: "TfC3",
        platform: "M5",
        desc: "GPU Fabric 3",
    },
    SensorLabel {
        key: "TfC5",
        platform: "M5",
        desc: "GPU Fabric 4",
    },
    SensorLabel {
        key: "TfC6",
        platform: "M5",
        desc: "GPU Fabric 8",
    },
    SensorLabel {
        key: "TfC7",
        platform: "M5",
        desc: "GPU Fabric 9",
    },
    SensorLabel {
        key: "TfC8",
        platform: "M5",
        desc: "GPU Fabric 10",
    },
    SensorLabel {
        key: "TfC9",
        platform: "M5",
        desc: "GPU Fabric 11",
    },
    SensorLabel {
        key: "TfCA",
        platform: "M5",
        desc: "GPU Fabric 12",
    },
    SensorLabel {
        key: "TfCD",
        platform: "M5",
        desc: "GPU Fabric 5",
    },
    SensorLabel {
        key: "TfCE",
        platform: "M5",
        desc: "GPU Fabric 6",
    },
    SensorLabel {
        key: "TfCF",
        platform: "M5",
        desc: "GPU Fabric 7",
    },
    SensorLabel {
        key: "Tg08",
        platform: "M5",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg0a",
        platform: "M5",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg0C",
        platform: "M5",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg0d",
        platform: "M5",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tg0g",
        platform: "M5",
        desc: "GPU 9",
    },
    SensorLabel {
        key: "Tg0j",
        platform: "M5",
        desc: "GPU 10",
    },
    SensorLabel {
        key: "Tg0O",
        platform: "M5",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg0R",
        platform: "M5",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0U",
        platform: "M5",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0X",
        platform: "M5",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg12",
        platform: "M5",
        desc: "GPU 11",
    },
    SensorLabel {
        key: "Tg16",
        platform: "M5",
        desc: "GPU 12",
    },
    SensorLabel {
        key: "Tg1c",
        platform: "M5",
        desc: "GPU 18",
    },
    SensorLabel {
        key: "Tg1I",
        platform: "M5",
        desc: "GPU 13",
    },
    SensorLabel {
        key: "Tg1k",
        platform: "M5",
        desc: "GPU 19",
    },
    SensorLabel {
        key: "Tg1M",
        platform: "M5",
        desc: "GPU 14",
    },
    SensorLabel {
        key: "Tg1o",
        platform: "M5",
        desc: "GPU 20",
    },
    SensorLabel {
        key: "Tg1Q",
        platform: "M5",
        desc: "GPU 15",
    },
    SensorLabel {
        key: "Tg1U",
        platform: "M5",
        desc: "GPU 16",
    },
    SensorLabel {
        key: "Tg1x",
        platform: "M5",
        desc: "GPU 21",
    },
    SensorLabel {
        key: "Tg1Y",
        platform: "M5",
        desc: "GPU 17",
    },
    SensorLabel {
        key: "Tg29",
        platform: "M5",
        desc: "GPU 22",
    },
    SensorLabel {
        key: "Tg2b",
        platform: "M5",
        desc: "GPU 27",
    },
    SensorLabel {
        key: "Tg2D",
        platform: "M5",
        desc: "GPU 23",
    },
    SensorLabel {
        key: "Tg2f",
        platform: "M5",
        desc: "GPU 28",
    },
    SensorLabel {
        key: "Tg2j",
        platform: "M5",
        desc: "GPU 29",
    },
    SensorLabel {
        key: "Tg2n",
        platform: "M5",
        desc: "GPU 30",
    },
    SensorLabel {
        key: "Tg2P",
        platform: "M5",
        desc: "GPU 24",
    },
    SensorLabel {
        key: "Tg2r",
        platform: "M5",
        desc: "GPU 31",
    },
    SensorLabel {
        key: "Tg2T",
        platform: "M5",
        desc: "GPU 25",
    },
    SensorLabel {
        key: "Tg2X",
        platform: "M5",
        desc: "GPU 26",
    },
    SensorLabel {
        key: "Tg3B",
        platform: "M5",
        desc: "GPU 32",
    },
    SensorLabel {
        key: "Tg3d",
        platform: "M5",
        desc: "GPU 37",
    },
    SensorLabel {
        key: "Tg3F",
        platform: "M5",
        desc: "GPU 33",
    },
    SensorLabel {
        key: "Tg3h",
        platform: "M5",
        desc: "GPU 38",
    },
    SensorLabel {
        key: "Tg3l",
        platform: "M5",
        desc: "GPU 39",
    },
    SensorLabel {
        key: "Tg3R",
        platform: "M5",
        desc: "GPU 34",
    },
    SensorLabel {
        key: "Tg3t",
        platform: "M5",
        desc: "GPU 40",
    },
    SensorLabel {
        key: "Tg3V",
        platform: "M5",
        desc: "GPU 35",
    },
    SensorLabel {
        key: "Tg3x",
        platform: "M5",
        desc: "GPU 41",
    },
    SensorLabel {
        key: "Tg3Z",
        platform: "M5",
        desc: "GPU 36",
    },
    SensorLabel {
        key: "Tg43",
        platform: "M5",
        desc: "GPU 42",
    },
    SensorLabel {
        key: "Tg4b",
        platform: "M5",
        desc: "GPU 49",
    },
    SensorLabel {
        key: "Tg4D",
        platform: "M5",
        desc: "GPU 43",
    },
    SensorLabel {
        key: "Tg4e",
        platform: "M5",
        desc: "GPU 50",
    },
    SensorLabel {
        key: "Tg4G",
        platform: "M5",
        desc: "GPU 44",
    },
    SensorLabel {
        key: "Tg4h",
        platform: "M5",
        desc: "GPU 51",
    },
    SensorLabel {
        key: "Tg4k",
        platform: "M5",
        desc: "GPU 52",
    },
    SensorLabel {
        key: "Tg4P",
        platform: "M5",
        desc: "GPU 45",
    },
    SensorLabel {
        key: "Tg4S",
        platform: "M5",
        desc: "GPU 46",
    },
    SensorLabel {
        key: "Tg4V",
        platform: "M5",
        desc: "GPU 47",
    },
    SensorLabel {
        key: "Tg4Y",
        platform: "M5",
        desc: "GPU 48",
    },
    SensorLabel {
        key: "Tg50",
        platform: "M5",
        desc: "GPU 53",
    },
    SensorLabel {
        key: "Tg53",
        platform: "M5",
        desc: "GPU 54",
    },
    SensorLabel {
        key: "Tg5b",
        platform: "M5",
        desc: "GPU 62",
    },
    SensorLabel {
        key: "Tg5C",
        platform: "M5",
        desc: "GPU 55",
    },
    SensorLabel {
        key: "Tg5F",
        platform: "M5",
        desc: "GPU 56",
    },
    SensorLabel {
        key: "Tg5h",
        platform: "M5",
        desc: "GPU 63",
    },
    SensorLabel {
        key: "Tg5I",
        platform: "M5",
        desc: "GPU 57",
    },
    SensorLabel {
        key: "Tg5L",
        platform: "M5",
        desc: "GPU 58",
    },
    SensorLabel {
        key: "Tg5O",
        platform: "M5",
        desc: "GPU 59",
    },
    SensorLabel {
        key: "Tg5q",
        platform: "M5",
        desc: "GPU 64",
    },
    SensorLabel {
        key: "Tg5R",
        platform: "M5",
        desc: "GPU 60",
    },
    SensorLabel {
        key: "Tg5t",
        platform: "M5",
        desc: "GPU 65",
    },
    SensorLabel {
        key: "Tg5Y",
        platform: "M5",
        desc: "GPU 61",
    },
    SensorLabel {
        key: "Tg63",
        platform: "M5",
        desc: "GPU 66",
    },
    SensorLabel {
        key: "Tg66",
        platform: "M5",
        desc: "GPU 67",
    },
    SensorLabel {
        key: "Tg69",
        platform: "M5",
        desc: "GPU 68",
    },
    SensorLabel {
        key: "Tg6C",
        platform: "M5",
        desc: "GPU 69",
    },
    SensorLabel {
        key: "Tg6e",
        platform: "M5",
        desc: "GPU 74",
    },
    SensorLabel {
        key: "Tg6F",
        platform: "M5",
        desc: "GPU 70",
    },
    SensorLabel {
        key: "Tg6h",
        platform: "M5",
        desc: "GPU 75",
    },
    SensorLabel {
        key: "Tg6I",
        platform: "M5",
        desc: "GPU 71",
    },
    SensorLabel {
        key: "Tg6L",
        platform: "M5",
        desc: "GPU 72",
    },
    SensorLabel {
        key: "Tg6O",
        platform: "M5",
        desc: "GPU 73",
    },
    SensorLabel {
        key: "Tg6q",
        platform: "M5",
        desc: "GPU 76",
    },
    SensorLabel {
        key: "Tg6t",
        platform: "M5",
        desc: "GPU 77",
    },
    SensorLabel {
        key: "Tg6w",
        platform: "M5",
        desc: "GPU 78",
    },
    SensorLabel {
        key: "Tg70",
        platform: "M5",
        desc: "GPU 79",
    },
    SensorLabel {
        key: "Tg73",
        platform: "M5",
        desc: "GPU 80",
    },
    SensorLabel {
        key: "Tg76",
        platform: "M5",
        desc: "GPU 81",
    },
    SensorLabel {
        key: "Tg7C",
        platform: "M5",
        desc: "GPU 82",
    },
    SensorLabel {
        key: "Tg7F",
        platform: "M5",
        desc: "GPU 83",
    },
    SensorLabel {
        key: "Tg7L",
        platform: "M5",
        desc: "GPU 84",
    },
    SensorLabel {
        key: "TN00",
        platform: "M5",
        desc: "Package 1",
    },
    SensorLabel {
        key: "TN01",
        platform: "M5",
        desc: "Package 2",
    },
    SensorLabel {
        key: "TN02",
        platform: "M5",
        desc: "Package 3",
    },
    SensorLabel {
        key: "TN03",
        platform: "M5",
        desc: "Package 4",
    },
    SensorLabel {
        key: "TN04",
        platform: "M5",
        desc: "Package 5",
    },
    SensorLabel {
        key: "TN05",
        platform: "M5",
        desc: "Package 6",
    },
    SensorLabel {
        key: "TN06",
        platform: "M5",
        desc: "Package 7",
    },
    SensorLabel {
        key: "TN07",
        platform: "M5",
        desc: "Package 8",
    },
    SensorLabel {
        key: "TPH3",
        platform: "M5",
        desc: "Power Heatsink 3",
    },
    SensorLabel {
        key: "Ts00",
        platform: "M5",
        desc: "SSD 1",
    },
    SensorLabel {
        key: "Ts04",
        platform: "M5",
        desc: "SSD 2",
    },
    SensorLabel {
        key: "Ts08",
        platform: "M5",
        desc: "SSD 3",
    },
    SensorLabel {
        key: "Ts0a",
        platform: "M5",
        desc: "SSD 10",
    },
    SensorLabel {
        key: "Ts0C",
        platform: "M5",
        desc: "SSD 4",
    },
    SensorLabel {
        key: "Ts0d",
        platform: "M5",
        desc: "SSD 11",
    },
    SensorLabel {
        key: "Ts0g",
        platform: "M5",
        desc: "SSD 12",
    },
    SensorLabel {
        key: "Ts0K",
        platform: "M5",
        desc: "SSD 5",
    },
    SensorLabel {
        key: "Ts0P",
        platform: "M5",
        desc: "SSD Controller 1",
    },
    SensorLabel {
        key: "Ts0R",
        platform: "M5",
        desc: "SSD 7",
    },
    SensorLabel {
        key: "Ts0U",
        platform: "M5",
        desc: "SSD 8",
    },
    SensorLabel {
        key: "Ts0X",
        platform: "M5",
        desc: "SSD 9",
    },
    SensorLabel {
        key: "Ts1P",
        platform: "M5",
        desc: "SSD Controller 2",
    },
    SensorLabel {
        key: "TUD0",
        platform: "M5",
        desc: "Uncore Die 1",
    },
    SensorLabel {
        key: "TUD1",
        platform: "M5",
        desc: "Uncore Die 2",
    },
    SensorLabel {
        key: "TUD2",
        platform: "M5",
        desc: "Uncore Die 3",
    },
    SensorLabel {
        key: "TUD3",
        platform: "M5",
        desc: "Uncore Die 4",
    },
    SensorLabel {
        key: "TUD4",
        platform: "M5",
        desc: "Uncore Die 5",
    },
    SensorLabel {
        key: "TUD5",
        platform: "M5",
        desc: "Uncore Die 6",
    },
    SensorLabel {
        key: "TUD6",
        platform: "M5",
        desc: "Uncore Die 7",
    },
    SensorLabel {
        key: "TUD7",
        platform: "M5",
        desc: "Uncore Die 8",
    },
    SensorLabel {
        key: "TUD8",
        platform: "M5",
        desc: "Uncore Die 9",
    },
    SensorLabel {
        key: "TUD9",
        platform: "M5",
        desc: "Uncore Die 10",
    },
    SensorLabel {
        key: "TUDa",
        platform: "M5",
        desc: "Uncore Die 11",
    },
    SensorLabel {
        key: "TUDb",
        platform: "M5",
        desc: "Uncore Die 12",
    },
    SensorLabel {
        key: "TUDc",
        platform: "M5",
        desc: "Uncore Die 13",
    },
    SensorLabel {
        key: "TUDd",
        platform: "M5",
        desc: "Uncore Die 14",
    },
    SensorLabel {
        key: "TUDe",
        platform: "M5",
        desc: "Uncore Die 15",
    },
    SensorLabel {
        key: "TUDf",
        platform: "M5",
        desc: "Uncore Die 16",
    },
    SensorLabel {
        key: "TUDX",
        platform: "M5",
        desc: "Uncore Die Max",
    },
    SensorLabel {
        key: "TVDA",
        platform: "M5",
        desc: "Virtual Die A",
    },
    SensorLabel {
        key: "TVDG",
        platform: "M5",
        desc: "Virtual Die G",
    },
    SensorLabel {
        key: "TVDM",
        platform: "M5",
        desc: "Virtual Die M",
    },
    SensorLabel {
        key: "TVMN",
        platform: "M5",
        desc: "Voltage Probe Max",
    },
    SensorLabel {
        key: "TVNN",
        platform: "M5",
        desc: "Voltage Probe Mirror Max",
    },
    SensorLabel {
        key: "Ta0b",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0c",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0e",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0f",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0g",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0h",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0O",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0P",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0Q",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0S",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0T",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Ta0V",
        platform: "M6",
        desc: "CPU Die Thermal Headroom",
    },
    SensorLabel {
        key: "Te07",
        platform: "M6",
        desc: "CPU Efficiency Probe 1",
    },
    SensorLabel {
        key: "Te08",
        platform: "M6",
        desc: "CPU Efficiency Probe 2",
    },
    SensorLabel {
        key: "Te09",
        platform: "M6",
        desc: "CPU Efficiency Probe 3",
    },
    SensorLabel {
        key: "Te0c",
        platform: "M6",
        desc: "SoC Die Probe 1",
    },
    SensorLabel {
        key: "Te0e",
        platform: "M6",
        desc: "SoC Die Probe 2",
    },
    SensorLabel {
        key: "Te0f",
        platform: "M6",
        desc: "SoC Die Probe 3",
    },
    SensorLabel {
        key: "Te0h",
        platform: "M6",
        desc: "SoC Die Probe 4",
    },
    SensorLabel {
        key: "Te0i",
        platform: "M6",
        desc: "SoC Die Probe 5",
    },
    SensorLabel {
        key: "TfC1",
        platform: "M6",
        desc: "SoC Fabric 2",
    },
    SensorLabel {
        key: "TfCD",
        platform: "M6",
        desc: "SoC Fabric 5",
    },
    SensorLabel {
        key: "Tg01",
        platform: "M6",
        desc: "GPU 1",
    },
    SensorLabel {
        key: "Tg07",
        platform: "M6",
        desc: "GPU 2",
    },
    SensorLabel {
        key: "Tg08",
        platform: "M6",
        desc: "GPU 3",
    },
    SensorLabel {
        key: "Tg09",
        platform: "M6",
        desc: "GPU 4",
    },
    SensorLabel {
        key: "Tg0a",
        platform: "M6",
        desc: "GPU 5",
    },
    SensorLabel {
        key: "Tg0b",
        platform: "M6",
        desc: "GPU 6",
    },
    SensorLabel {
        key: "Tg0c",
        platform: "M6",
        desc: "GPU 7",
    },
    SensorLabel {
        key: "Tg0d",
        platform: "M6",
        desc: "GPU 8",
    },
    SensorLabel {
        key: "Tg10",
        platform: "M6",
        desc: "GPU 9",
    },
    SensorLabel {
        key: "Tg17",
        platform: "M6",
        desc: "GPU 10",
    },
    SensorLabel {
        key: "Tg1a",
        platform: "M6",
        desc: "GPU 11",
    },
    SensorLabel {
        key: "Tg1b",
        platform: "M6",
        desc: "GPU 12",
    },
    SensorLabel {
        key: "Tg1c",
        platform: "M6",
        desc: "GPU 13",
    },
    SensorLabel {
        key: "Tg1d",
        platform: "M6",
        desc: "GPU 14",
    },
    SensorLabel {
        key: "Tg1e",
        platform: "M6",
        desc: "GPU 15",
    },
    SensorLabel {
        key: "Tg1f",
        platform: "M6",
        desc: "GPU 16",
    },
    SensorLabel {
        key: "Tg1g",
        platform: "M6",
        desc: "GPU 17",
    },
    SensorLabel {
        key: "Tg1h",
        platform: "M6",
        desc: "GPU 18",
    },
    SensorLabel {
        key: "THSP",
        platform: "M6",
        desc: "Drive Bay Proximity S",
    },
    SensorLabel {
        key: "TN00",
        platform: "M6",
        desc: "Package 1",
    },
    SensorLabel {
        key: "TN01",
        platform: "M6",
        desc: "Package 2",
    },
    SensorLabel {
        key: "Tp05",
        platform: "M6",
        desc: "CPU Performance Core 3 Probe 2",
    },
    SensorLabel {
        key: "Tp07",
        platform: "M6",
        desc: "CPU Super Core 1 Probe 1",
    },
    SensorLabel {
        key: "Tp09",
        platform: "M6",
        desc: "CPU Super Core 1 Probe 2",
    },
    SensorLabel {
        key: "Tp0A",
        platform: "M6",
        desc: "CPU Probe 4",
    },
    SensorLabel {
        key: "Tp0b",
        platform: "M6",
        desc: "CPU Performance Core 4 Probe 2",
    },
    SensorLabel {
        key: "Tp0d",
        platform: "M6",
        desc: "CPU Performance Core 3 Probe 1",
    },
    SensorLabel {
        key: "Tp0E",
        platform: "M6",
        desc: "CPU Performance Core 1 Probe 2",
    },
    SensorLabel {
        key: "Tp0g",
        platform: "M6",
        desc: "CPU Super Core 2 Probe 2",
    },
    SensorLabel {
        key: "Tp0G",
        platform: "M6",
        desc: "CPU Performance Core 2 Probe 2",
    },
    SensorLabel {
        key: "Tp0I",
        platform: "M6",
        desc: "CPU Performance Core 1 Probe 1",
    },
    SensorLabel {
        key: "Tp0j",
        platform: "M6",
        desc: "CPU Super Core 2 Probe 1",
    },
    SensorLabel {
        key: "Tp0L",
        platform: "M6",
        desc: "CPU Performance Core 2 Probe 1",
    },
    SensorLabel {
        key: "Tp0m",
        platform: "M6",
        desc: "CPU Performance Core 4 Probe 1",
    },
    SensorLabel {
        key: "Tp0o",
        platform: "M6",
        desc: "CPU Probe 14",
    },
    SensorLabel {
        key: "Tp0r",
        platform: "M6",
        desc: "CPU Probe 15",
    },
    SensorLabel {
        key: "Tp0t",
        platform: "M6",
        desc: "CPU Probe 16",
    },
    SensorLabel {
        key: "Tp0u",
        platform: "M6",
        desc: "CPU Probe 17",
    },
    SensorLabel {
        key: "Tp0w",
        platform: "M6",
        desc: "CPU Probe 18",
    },
    SensorLabel {
        key: "Tp0x",
        platform: "M6",
        desc: "CPU Probe 19",
    },
    SensorLabel {
        key: "Tp0y",
        platform: "M6",
        desc: "CPU Probe 20",
    },
    SensorLabel {
        key: "Tp0z",
        platform: "M6",
        desc: "CPU Probe 21",
    },
    SensorLabel {
        key: "TPDG",
        platform: "M6",
        desc: "Power Delivery IC 27",
    },
    SensorLabel {
        key: "TPDH",
        platform: "M6",
        desc: "Power Delivery IC 28",
    },
    SensorLabel {
        key: "TPDI",
        platform: "M6",
        desc: "Power Delivery IC 29",
    },
    SensorLabel {
        key: "TPDJ",
        platform: "M6",
        desc: "Power Delivery IC 30",
    },
    SensorLabel {
        key: "TPDK",
        platform: "M6",
        desc: "Power Delivery IC 31",
    },
    SensorLabel {
        key: "TPDL",
        platform: "M6",
        desc: "Power Delivery IC 32",
    },
    SensorLabel {
        key: "TPDM",
        platform: "M6",
        desc: "Power Delivery IC 33",
    },
    SensorLabel {
        key: "TPDN",
        platform: "M6",
        desc: "Power Delivery IC 34",
    },
    SensorLabel {
        key: "TRDA",
        platform: "M6",
        desc: "RF Delivery 21",
    },
    SensorLabel {
        key: "TRDC",
        platform: "M6",
        desc: "RF Delivery 22",
    },
    SensorLabel {
        key: "TRDE",
        platform: "M6",
        desc: "RF Delivery 23",
    },
    SensorLabel {
        key: "TRDF",
        platform: "M6",
        desc: "RF Delivery 24",
    },
    SensorLabel {
        key: "TRDG",
        platform: "M6",
        desc: "RF Delivery 25",
    },
    SensorLabel {
        key: "Ts00",
        platform: "M6",
        desc: "SoC Die Probe 6",
    },
    SensorLabel {
        key: "Ts01",
        platform: "M6",
        desc: "SoC Die Probe 7",
    },
    SensorLabel {
        key: "Ts02",
        platform: "M6",
        desc: "SoC Die Probe 8",
    },
    SensorLabel {
        key: "Ts03",
        platform: "M6",
        desc: "SoC Die Probe 9",
    },
    SensorLabel {
        key: "Ts04",
        platform: "M6",
        desc: "SoC Die Probe 10",
    },
    SensorLabel {
        key: "Ts06",
        platform: "M6",
        desc: "SoC Die Probe 11",
    },
    SensorLabel {
        key: "Ts07",
        platform: "M6",
        desc: "SoC Die Probe 12",
    },
    SensorLabel {
        key: "Ts08",
        platform: "M6",
        desc: "SoC Die Probe 13",
    },
    SensorLabel {
        key: "TSCB",
        platform: "M6",
        desc: "System Controller B",
    },
    SensorLabel {
        key: "TUVS",
        platform: "M6",
        desc: "Uncore Voltage S",
    },
    SensorLabel {
        key: "TVDA",
        platform: "M6",
        desc: "Virtual Die A",
    },
    SensorLabel {
        key: "TVDE",
        platform: "M6",
        desc: "Virtual Die E",
    },
    SensorLabel {
        key: "TVDG",
        platform: "M6",
        desc: "Virtual Die GPU",
    },
    SensorLabel {
        key: "TVDP",
        platform: "M6",
        desc: "Virtual Die P",
    },
    SensorLabel {
        key: "TVNS",
        platform: "M6",
        desc: "Voltage Probe Summary",
    },
];

/// Look up a display name trying each platform in priority order (most specific first).
pub fn describe(key: &str, platforms: &[&str]) -> Option<&'static str> {
    for platform in platforms {
        if let Some(label) = SENSOR_LABELS
            .iter()
            .find(|l| l.key == key && l.platform == *platform)
        {
            return Some(label.desc);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefers_the_most_specific_platform() {
        assert_eq!(
            describe("Tp0e", &["M2 Base", "M2", "Apple"]),
            Some("CPU Core Group 1")
        );
        assert_eq!(
            describe("Tp00", &["M2 Base", "M2", "Apple"]),
            Some("CPU Performance Core 1")
        );
        assert_eq!(
            describe("TCMz", &["M2 Base", "M2", "Apple"]),
            Some("CPU Die Max")
        );
        assert_eq!(describe("NOPE", &["Apple"]), None);
    }
}
