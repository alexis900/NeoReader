use crate::app::prelude::*;

impl App {
    pub(crate) fn tap_wifi(&mut self, action: Action) -> bool {
        match action {
            Action::ToggleWifi | Action::ToggleAirplaneMode => {
                let enabled = !self.wifi_status.enabled;
                self.wifi_status.enabled = enabled;
                if !enabled {
                    self.wifi_status.connected = false;
                }
                self.wifi_change = Some(enabled);
                true
            }
            Action::RefreshWifi => {
                self.wifi_status = platform::wifi::status();
                true
            }
            Action::OpenWifiNetworks if self.screen == Screen::Settings => {
                self.subpage = Some(SettingsSubpage::WifiNetworks);
                self.wifi_scan_page = 0;
                self.keyboard_shift = false;
                self.keyboard_symbols = false;
                self.scan_wifi_networks();
                true
            }
            Action::ScanWifi => {
                self.scan_wifi_networks();
                true
            }
            Action::SelectWifiNetwork(index) => {
                let Some(network) = self.wifi_networks.get(index).cloned() else {
                    return false;
                };
                if !self.wifi_status.enabled {
                    return false;
                }
                self.wifi_message = None;
                if network.secured && !network.known {
                    self.wifi_target_ssid = Some(network.ssid);
                    self.wifi_target_key_mgmt = network.key_mgmt;
                    self.wifi_password.clear();
                    self.subpage = Some(SettingsSubpage::WifiPassword);
                    self.keyboard_shift = false;
                    self.keyboard_symbols = false;
                    true
                } else {
                    self.wifi_connect_request = Some(WifiConnectRequest {
                        ssid: network.ssid,
                        password: None,
                        open: !network.secured,
                        known: network.known,
                        key_mgmt: network.key_mgmt,
                    });
                    true
                }
            }
            Action::ForgetWifiNetwork(index) => {
                let Some(network) = self.wifi_networks.get(index).cloned() else {
                    return false;
                };
                if !network.known {
                    return false;
                }
                let Some(netid) = network.netid else {
                    return false;
                };
                self.wifi_message = None;
                self.wifi_forget_request = Some(WifiForgetRequest {
                    netid,
                    ssid: network.ssid,
                });
                true
            }
            Action::WifiPagePrev => {
                if self.wifi_scan_page == 0 {
                    return false;
                }
                self.wifi_scan_page -= 1;
                true
            }
            Action::WifiPageNext => {
                let total = self
                    .wifi_networks
                    .len()
                    .div_ceil(WIFI_NETWORKS_PER_PAGE)
                    .max(1);
                if self.wifi_scan_page + 1 >= total {
                    return false;
                }
                self.wifi_scan_page += 1;
                true
            }
            Action::BackToWifi if self.screen == Screen::Settings => {
                self.subpage = Some(SettingsSubpage::Wifi);
                self.wifi_message = None;
                self.refresh_wifi();
                true
            }
            Action::BackToWifiNetworks
                if self.screen == Screen::Settings
                    && self.subpage == Some(SettingsSubpage::WifiPassword) =>
            {
                self.subpage = Some(SettingsSubpage::WifiNetworks);
                self.wifi_message = None;
                self.wifi_password.clear();
                self.wifi_target_ssid = None;
                self.wifi_target_key_mgmt.clear();
                true
            }
            _ => false,
        }
    }
}
