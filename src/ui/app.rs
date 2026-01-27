use iced::{
    executor, 
    widget::{column, container, row, button, text, text_input, pick_list, scrollable},
    Application, Command, Element, Theme,
};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use crate::connections::{Connection, ConnectionType};
use crate::config::{ConnectionConfig, get_config_path};
use crate::connections::handlers::{ConnectionHandler, create_handler};
use crate::ui::terminal::TerminalBuffer;

pub struct ConnectionManager {
    config: ConnectionConfig,
    selected_connection: Option<String>,
    new_connection: NewConnectionForm,
    show_form: bool,
    message: Option<String>,
    current_config_path: PathBuf,
    active_connection: Option<(Connection, Arc<Mutex<TerminalBuffer>>)>,
    connection_handler: Option<Arc<dyn ConnectionHandler>>,
    terminal_input: String,
}

#[derive(Debug, Clone)]
struct NewConnectionForm {
    name: String,
    host: String,
    port: String,
    username: String,
    password: String,
    description: String,
    connection_type: ConnectionType,
    timeout: String,
}

impl Default for NewConnectionForm {
    fn default() -> Self {
        Self {
            name: String::new(),
            host: String::new(),
            port: "22".to_string(),
            username: String::new(),
            password: String::new(),
            description: String::new(),
            connection_type: ConnectionType::SSH,
            timeout: "30".to_string(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    AddConnectionPressed,
    SaveConnectionPressed,
    CancelPressed,
    DeleteConnectionPressed,
    ConnectPressed,
    FormNameChanged(String),
    FormHostChanged(String),
    FormPortChanged(String),
    FormUsernameChanged(String),
    FormPasswordChanged(String),
    FormDescriptionChanged(String),
    FormTypeChanged(ConnectionType),
    FormTimeoutChanged(String),
    ConnectionSelected(String),
    SaveConfigDialogPressed,
    LoadConfigDialogPressed,
    ConfigFileSelected(Option<PathBuf>),
    LoadConfigFileSelected(Option<PathBuf>),
    ConnectionEstablished(String),
    ConnectionFailed(String),
    TerminalInputChanged(String),
    TerminalSendPressed,
    DisconnectPressed,
    BackToConnectionsPressed,
    ReceiveData(String),
}

impl Application for ConnectionManager {
    type Message = Message;
    type Theme = Theme;
    type Executor = executor::Default;
    type Flags = ();

    fn new(_flags: Self::Flags) -> (Self, Command<Message>) {
        let config_path = get_config_path();
        let mut app = Self {
            config: ConnectionConfig::new(),
            selected_connection: None,
            new_connection: NewConnectionForm::default(),
            show_form: false,
            message: None,
            current_config_path: config_path.clone(),
            active_connection: None,
            connection_handler: None,
            terminal_input: String::new(),
        };

        // Try to load configuration
        if let Ok(config) = ConnectionConfig::load(&config_path) {
            app.config = config;
        }

        (app, Command::none())
    }

    fn title(&self) -> String {
        String::from("PuTTY Configurator")
    }

    fn update(&mut self, message: Message) -> Command<Message> {
        match message {
            Message::AddConnectionPressed => {
                self.show_form = true;
                self.new_connection = NewConnectionForm::default();
            }
            Message::CancelPressed => {
                self.show_form = false;
                self.new_connection = NewConnectionForm::default();
            }
            Message::SaveConnectionPressed => {
                if self.validate_form() {
                    let conn = self.build_connection();
                    self.config.add_connection(conn);
                    self.show_form = false;
                    self.new_connection = NewConnectionForm::default();
                    self.message = Some("Connection saved successfully!".to_string());
                    let _ = self.config.save(&self.current_config_path);
                } else {
                    self.message = Some("Please fill in all required fields".to_string());
                }
            }
            Message::DeleteConnectionPressed => {
                if let Some(id) = &self.selected_connection.clone() {
                    self.config.remove_connection(id);
                    self.selected_connection = None;
                    self.message = Some("Connection deleted".to_string());
                    let _ = self.config.save(&self.current_config_path);
                }
            }
            Message::ConnectPressed => {
                if let Some(id) = &self.selected_connection {
                    if let Some(conn) = self.config.get_connection(id) {
                        let conn_clone = conn.clone();
                        
                        // Create handler
                        match create_handler(conn_clone.clone()) {
                            Ok(handler) => {
                                let terminal_buffer = Arc::new(Mutex::new(TerminalBuffer::new(1000)));
                                
                                self.active_connection = Some((conn_clone.clone(), terminal_buffer.clone()));
                                self.connection_handler = Some(handler.clone());
                                
                                // Try to connect
                                let handler_clone = handler.clone();
                                self.message = Some(format!("Connecting to {}...", conn_clone.name));
                                
                                return Command::perform(
                                    async move {
                                        handler_clone.connect().await
                                    },
                                    |result| match result {
                                        Ok(_) => Message::ConnectionEstablished("Connected successfully!".to_string()),
                                        Err(e) => Message::ConnectionFailed(e),
                                    },
                                );
                            }
                            Err(e) => {
                                self.message = Some(format!("❌ Failed to create handler: {}", e));
                            }
                        }
                    }
                }
            }
            Message::FormNameChanged(name) => {
                self.new_connection.name = name;
            }
            Message::FormHostChanged(host) => {
                self.new_connection.host = host;
            }
            Message::FormPortChanged(port) => {
                self.new_connection.port = port;
            }
            Message::FormUsernameChanged(username) => {
                self.new_connection.username = username;
            }
            Message::FormPasswordChanged(password) => {
                self.new_connection.password = password;
            }
            Message::FormDescriptionChanged(description) => {
                self.new_connection.description = description;
            }
            Message::FormTypeChanged(conn_type) => {
                self.new_connection.connection_type = conn_type;
            }
            Message::FormTimeoutChanged(timeout) => {
                self.new_connection.timeout = timeout;
            }
            Message::ConnectionSelected(id) => {
                self.selected_connection = Some(id);
                self.message = None;
            }
            Message::SaveConfigDialogPressed => {
                let config_dir = self.current_config_path.parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| PathBuf::from("."));
                
                return Command::perform(
                    async move {
                        rfd::AsyncFileDialog::new()
                            .set_directory(&config_dir)
                            .set_file_name("connections.json")
                            .add_filter("JSON", &["json"])
                            .save_file()
                            .await
                            .map(|file| file.path().to_path_buf())
                    },
                    Message::ConfigFileSelected,
                );
            }
            Message::LoadConfigDialogPressed => {
                let config_dir = self.current_config_path.parent()
                    .map(|p| p.to_path_buf())
                    .unwrap_or_else(|| PathBuf::from("."));
                
                return Command::perform(
                    async move {
                        rfd::AsyncFileDialog::new()
                            .set_directory(&config_dir)
                            .add_filter("JSON", &["json"])
                            .pick_file()
                            .await
                            .map(|file| file.path().to_path_buf())
                    },
                    Message::LoadConfigFileSelected,
                );
            }
            Message::ConfigFileSelected(Some(path)) => {
                match self.config.save(&path) {
                    Ok(_) => {
                        self.current_config_path = path.clone();
                        self.message = Some(format!("✅ Saved: {}", path.file_name().unwrap_or_default().to_string_lossy()));
                    }
                    Err(e) => {
                        self.message = Some(format!("❌ Error saving: {}", e));
                    }
                }
            }
            Message::ConfigFileSelected(None) => {
                self.message = Some("Save cancelled".to_string());
            }
            Message::LoadConfigFileSelected(Some(path)) => {
                match ConnectionConfig::load(&path) {
                    Ok(config) => {
                        self.config = config;
                        self.current_config_path = path.clone();
                        self.selected_connection = None;
                        self.message = Some(format!("✅ Loaded: {}", path.file_name().unwrap_or_default().to_string_lossy()));
                    }
                    Err(e) => {
                        self.message = Some(format!("❌ Error loading: {}", e));
                    }
                }
            }
            Message::LoadConfigFileSelected(None) => {
                self.message = Some("Load cancelled".to_string());
            }
            Message::ConnectionEstablished(msg) => {
                self.message = Some(format!("✅ {}", msg));
            }
            Message::ConnectionFailed(err) => {
                self.message = Some(format!("❌ Connection failed: {}", err));
                self.active_connection = None;
                self.connection_handler = None;
            }
            Message::TerminalInputChanged(input) => {
                self.terminal_input = input;
            }
            Message::TerminalSendPressed => {
                if let Some((_, buffer)) = &self.active_connection {
                    if let Some(handler) = &self.connection_handler {
                        let data = format!("{}\n", self.terminal_input);
                        let handler_clone = handler.clone();
                        let buffer_clone = buffer.clone();
                        let terminal_input = self.terminal_input.clone();
                        
                        // Add input to terminal
                        if let Ok(mut buf) = buffer.lock() {
                            buf.add_line(format!("> {}", terminal_input));
                        }
                        self.terminal_input.clear();
                        
                        // Send data and then receive response
                        return Command::perform(
                            async move {
                                // Send the data
                                handler_clone.send(&data).await?;
                                
                                // Small delay to allow server to respond
                                tokio::time::sleep(tokio::time::Duration::from_millis(100)).await;
                                
                                // Try to receive response
                                match handler_clone.receive().await {
                                    Ok(response) => Ok(response),
                                    Err(_) => Ok(String::new()), // Don't fail on receive timeout
                                }
                            },
                            move |result| match result {
                                Ok(response) => {
                                    if !response.is_empty() {
                                        Message::ReceiveData(response)
                                    } else {
                                        Message::ReceiveData("Data sent".to_string())
                                    }
                                }
                                Err(e) => Message::ConnectionFailed(e),
                            },
                        );
                    }
                }
            }
            Message::DisconnectPressed => {
                if let Some(handler) = &self.connection_handler {
                    let handler_clone = handler.clone();
                    self.active_connection = None;
                    self.connection_handler = None;
                    self.terminal_input.clear();
                    self.message = Some("Disconnected".to_string());
                    
                    return Command::perform(
                        async move {
                            handler_clone.disconnect().await
                        },
                        |_| Message::ConnectionFailed("Disconnected".to_string()),
                    );
                }
            }
            Message::BackToConnectionsPressed => {
                // Return to connection list without disconnecting
                self.active_connection = None;
                self.connection_handler = None;
                self.terminal_input.clear();
                self.show_form = false;
            }
            Message::ReceiveData(data) => {
                if let Some((_, buffer)) = &self.active_connection {
                    if let Ok(mut buf) = buffer.lock() {
                        buf.add_output(data);
                    }
                }
            }
        }

        Command::none()
    }

    fn view(&self) -> Element<Message> {
        let base_content = if self.show_form {
            self.render_form()
        } else {
            self.render_main_view()
        };

        // If terminal is active, show it in full view
        if self.active_connection.is_some() {
            let terminal_view = self.render_terminal_view();
            terminal_view
        } else {
            base_content
        }
    }

    fn theme(&self) -> Self::Theme {
        Theme::Dark
    }
}

impl ConnectionManager {
    fn validate_form(&self) -> bool {
        !self.new_connection.name.is_empty()
            && !self.new_connection.host.is_empty()
            && !self.new_connection.port.is_empty()
    }

    fn build_connection(&self) -> Connection {
        let mut conn = Connection::new(
            self.new_connection.name.clone(),
            self.new_connection.connection_type,
            self.new_connection.host.clone(),
            self.new_connection.port.parse().unwrap_or(22),
        );

        if !self.new_connection.username.is_empty()
            && !self.new_connection.password.is_empty()
        {
            conn = conn.with_credentials(
                self.new_connection.username.clone(),
                self.new_connection.password.clone(),
            );
        }

        if !self.new_connection.description.is_empty() {
            conn = conn.with_description(self.new_connection.description.clone());
        }

        if let Ok(timeout) = self.new_connection.timeout.parse() {
            conn = conn.with_timeout(timeout);
        }

        conn
    }

    fn render_main_view(&self) -> Element<Message> {
        let connections_list: Element<Message> = if self.config.list_connections().is_empty() {
            text("No connections added yet")
                .width(iced::Length::Fill)
                .into()
        } else {
            let items: Vec<Element<Message>> = self.config.list_connections()
                .iter()
                .map(|conn| {
                    button(
                        text(format!("{} ({}:{})", conn.name, conn.host, conn.port))
                            .width(iced::Length::Fill),
                    )
                    .width(iced::Length::Fill)
                    .on_press(Message::ConnectionSelected(conn.id.clone()))
                    .into()
                })
                .collect();

            column(items)
                .padding(10)
                .spacing(10)
                .into()
        };

        let connections_panel = container(connections_list)
            .width(iced::Length::FillPortion(2))
            .height(iced::Length::Fill)
            .padding(10);

        let details_panel = if let Some(selected_id) = &self.selected_connection {
            if let Some(conn) = self.config.get_connection(selected_id) {
                self.render_connection_details(conn)
            } else {
                text("Connection not found").into()
            }
        } else {
            text("Select a connection to view details").into()
        };

        let details_container = container(details_panel)
            .width(iced::Length::FillPortion(1))
            .height(iced::Length::Fill)
            .padding(10);

        let main_row = row![connections_panel, details_container]
            .height(iced::Length::Fill)
            .spacing(10);

        let add_button = button("+ Add Connection")
            .on_press(Message::AddConnectionPressed)
            .padding(10);

        let connect_button = if self.selected_connection.is_some() {
            button("Connect")
                .on_press(Message::ConnectPressed)
                .padding(10)
        } else {
            button("Connect").padding(10)
        };

        let delete_button = if self.selected_connection.is_some() {
            button("Delete")
                .on_press(Message::DeleteConnectionPressed)
                .padding(10)
        } else {
            button("Delete").padding(10)
        };

        let save_button = button("💾 Save Config")
            .on_press(Message::SaveConfigDialogPressed)
            .padding(10);

        let load_button = button("📂 Load Config")
            .on_press(Message::LoadConfigDialogPressed)
            .padding(10);

        let button_row = row![add_button, connect_button, delete_button, save_button, load_button]
            .spacing(10)
            .padding(10);

        let message_text: Element<Message> = if let Some(msg) = &self.message {
            text(msg.clone()).into()
        } else {
            text("").into()
        };

        let config_path = &self.current_config_path;
        let status_bar = text(format!(
            "Config: {} | Connections: {}",
            config_path.file_name().unwrap_or_default().to_string_lossy(),
            self.config.list_connections().len()
        ))
        .size(10);

        column![
            message_text,
            main_row,
            button_row,
            status_bar,
        ]
        .spacing(10)
        .into()
    }

    fn render_connection_details(&self, conn: &Connection) -> Element<Message> {
        let detail_elements: Vec<Element<Message>> = vec![
            text(format!("Name: {}", conn.name)).size(18).into(),
            text(format!("Type: {}", conn.connection_type)).into(),
            text(format!("Host: {}", conn.host)).into(),
            text(format!("Port: {}", conn.port)).into(),
            text(format!(
                "Username: {}",
                conn.username.as_ref().unwrap_or(&"Not set".to_string())
            )).into(),
            text(format!("Timeout: {}s", conn.timeout)).into(),
            if let Some(desc) = &conn.description {
                text(format!("Description: {}", desc)).into()
            } else {
                text("").into()
            },
        ];

        column(detail_elements)
            .spacing(8)
            .padding(10)
            .into()
    }

    fn render_form(&self) -> Element<Message> {
        let form = column![
            text("Add New Connection").size(20),
            text("Name:"),
            text_input("Connection name", &self.new_connection.name)
                .on_input(Message::FormNameChanged)
                .width(iced::Length::Fill),
            text("Type:"),
            pick_list(
                &[ConnectionType::SSH, ConnectionType::Telnet, ConnectionType::Serial][..],
                Some(self.new_connection.connection_type),
                Message::FormTypeChanged,
            ),
            text("Host:"),
            text_input("Hostname or IP", &self.new_connection.host)
                .on_input(Message::FormHostChanged)
                .width(iced::Length::Fill),
            text("Port:"),
            text_input("Port number", &self.new_connection.port)
                .on_input(Message::FormPortChanged)
                .width(iced::Length::Fill),
            text("Username:"),
            text_input("Username (optional)", &self.new_connection.username)
                .on_input(Message::FormUsernameChanged)
                .width(iced::Length::Fill),
            text("Password:"),
            text_input("Password (optional)", &self.new_connection.password)
                .on_input(Message::FormPasswordChanged)
                .width(iced::Length::Fill),
            text("Description:"),
            text_input("Description (optional)", &self.new_connection.description)
                .on_input(Message::FormDescriptionChanged)
                .width(iced::Length::Fill),
            text("Timeout (seconds):"),
            text_input("Timeout", &self.new_connection.timeout)
                .on_input(Message::FormTimeoutChanged)
                .width(iced::Length::Fill),
            row![
                button("✅ Save").on_press(Message::SaveConnectionPressed).padding(10),
                button("❌ Cancel").on_press(Message::CancelPressed).padding(10),
            ]
            .spacing(10)
            .width(iced::Length::Fill),
        ]
        .spacing(10)
        .padding(20)
        .width(iced::Length::Fill);

        container(form)
            .width(iced::Length::Fill)
            .height(iced::Length::Fill)
            .into()
    }

    fn render_terminal_view(&self) -> Element<Message> {
        if let Some((conn, buffer)) = &self.active_connection {
            let buf = buffer.lock().unwrap();
            let lines = buf.get_lines();
            
            let terminal_output: Element<Message> = {
                let output_text = lines.join("\n");
                let scroll = scrollable(
                    text(output_text)
                        .width(iced::Length::Fill)
                );
                
                container(scroll)
                    .width(iced::Length::Fill)
                    .height(iced::Length::FillPortion(4))
                    .padding(10)
                    .into()
            };
            
            let input_row = row![
                text_input("Type command and press ENTER to send...", &self.terminal_input)
                    .on_input(Message::TerminalInputChanged)
                    .on_submit(Message::TerminalSendPressed)
                    .width(iced::Length::Fill),
                button("Send")
                    .on_press(Message::TerminalSendPressed)
                    .padding(10),
            ]
            .spacing(10)
            .padding(10)
            .width(iced::Length::Fill);
            
            let header = row![
                text(format!("Terminal: {} ({}:{})", conn.name, conn.host, conn.port))
                    .width(iced::Length::Fill),
                button("Back")
                    .on_press(Message::BackToConnectionsPressed)
                    .padding(10),
                button("Disconnect")
                    .on_press(Message::DisconnectPressed)
                    .padding(10),
            ]
            .spacing(10)
            .padding(10)
            .width(iced::Length::Fill);
            
            column![
                header,
                terminal_output,
                input_row,
            ]
            .spacing(10)
            .into()
        } else {
            text("No active connection").into()
        }
    }
}

