with Ada.Strings.Fixed;

package body Ricemath_Cosmo.Config with
    SPARK_Mode => Off --  Text scanner with vectors.
is
   type Bytes is array (Natural range <>) of Character;

   Key_Buf : constant := 96;

   function Kind_Text (Kind : Config_Kind) return String
   is (case Kind is
         when None              => "",
         when Unknown_Key       => "unknown key",
         when Unknown_Set       => "unknown set name",
         when Bad_Number        => "not a finite number",
         when Out_Of_Range      => "value outside its range",
         when Negative_Std_Dev  => "negative standard deviation",
         when Bad_Syntax        => "text outside the accepted syntax",
         when Too_Deep          => "block deeper than two levels",
         when Duplicate_Key     => "key occurs two times",
         when Duplicate_Section => "section occurs two times",
         when Not_Supported     => "YAML outside the accepted subset");

   function Message (E : Config_Error) return String
   is ("line "
       & Ada.Strings.Fixed.Trim (Natural'Image (E.Line), Ada.Strings.Left)
       & ": "
       & Kind_Text (E.Kind));

   function Mk
     (Kind : Config_Kind; Line, Start, Finish : Natural) return Config_Error
   is (Kind => Kind, Line => Line, Start => Start, Finish => Finish);

   function Ch (B : Bytes; I : Integer) return Character
   is (if I < 0 or else I > B'Last then ASCII.NUL else B (I));

   function Is_Ws (C : Character) return Boolean
   is (C = ' ' or else C = ASCII.HT);

   function Is_Alnum (C : Character) return Boolean
   is (C in '0' .. '9' | 'a' .. 'z' | 'A' .. 'Z');

   function Sub (B : Bytes; S, E : Integer) return String is
      R : String (1 .. Integer'Max (0, E - S)) := [others => ' '];
   begin
      if S < 0 or else E > B'Last + 1 or else S > E then
         return "";
      end if;
      for I in S .. E - 1 loop
         R (I - S + 1) := B (I);
      end loop;
      return R;
   end Sub;

   function Contains (S : String; C : Character) return Boolean is
   begin
      for X of S loop
         if X = C then
            return True;
         end if;
      end loop;
      return False;
   end Contains;

   function To_Bytes (Text : String) return Bytes is
      B : Bytes (0 .. Text'Length - 1) := [others => ' '];
   begin
      for I in B'Range loop
         B (I) := Text (Text'First + I);
      end loop;
      return B;
   end To_Bytes;

   function Env_Key (Name : String; Ok : out Boolean) return String is
      Buf : String (1 .. Key_Buf) := [others => ' '];
      N   : Natural := 0;
      I   : Natural := Name'First;
      C   : Character;
   begin
      Ok := True;
      while I <= Name'Last loop
         C := Name (I);
         if not (Is_Alnum (C) or else C = '_') or else N >= Key_Buf then
            Ok := False;
            return "";
         end if;
         N := N + 1;
         if C = '_' and then I < Name'Last and then Name (I + 1) = '_' then
            Buf (N) := '.';
            I := I + 2;
         else
            Buf (N) :=
              (if C in 'A' .. 'Z'
               then Character'Val (Character'Pos (C) + 32)
               else C);
            I := I + 1;
         end if;
      end loop;
      return Buf (1 .. N);
   end Env_Key;

   function Full_Key
     (Text : String; E : Entry_Rec; Error : out Config_Error) return String
   is
      B   : constant Bytes := To_Bytes (Text);
      Buf : String (1 .. Key_Buf) := [others => ' '];
      N   : Natural := 0;
      Bad : Boolean := False;

      procedure Put (S : String) is
      begin
         for C of S loop
            if N >= Key_Buf then
               Bad := True;
               return;
            end if;
            N := N + 1;
            Buf (N) := C;
         end loop;
      end Put;
   begin
      Error := (others => <>);
      if E.Is_Env then
         declare
            Ok : Boolean;
            K  : constant String := Env_Key (Sub (B, E.Ks, E.Ke), Ok);
         begin
            if not Ok then
               Error := Mk (Unknown_Key, E.Line, E.Ks, E.Ke);
            end if;
            return K;
         end;
      end if;
      if E.Pe > E.Ps then
         Put (Sub (B, E.Ps, E.Pe));
         if Sub (B, E.Ks, E.Ke) /= "set" and then not Bad then
            Put (".");
            Put (Sub (B, E.Ks, E.Ke));
         end if;
      else
         Put (Sub (B, E.Ks, E.Ke));
      end if;
      if Bad then
         Error := Mk (Unknown_Key, E.Line, E.Ks, E.Ke);
         return "";
      end if;
      return Buf (1 .. N);
   end Full_Key;

   --  End of the content of [S, E) without the comment and the trailing
   --  white space.
   function Content_End (B : Bytes; S, E : Integer) return Integer is
      Q   : Character := ASCII.NUL;
      Cut : Integer := E;
      C   : Character;
   begin
      for I in S .. E - 1 loop
         C := Ch (B, I);
         if Q /= ASCII.NUL then
            if C = Q then
               Q := ASCII.NUL;
            end if;
         elsif C = ''' or else C = '"' then
            Q := C;
         elsif C = '#' and then (I = S or else Is_Ws (Ch (B, I - 1))) then
            Cut := I;
            exit;
         end if;
      end loop;
      while Cut > S and then Is_Ws (Ch (B, Cut - 1)) loop
         Cut := Cut - 1;
      end loop;
      return Cut;
   end Content_End;

   --  Splits [Cs, Ce) into key: value; an empty value range is a header.
   procedure Parse_Kv
     (B                : Bytes;
      Line, Cs, Ce     : Natural;
      Ks, Ke, Vs, Ve   : out Natural;
      Err              : out Config_Error)
   is
      C0    : constant Character := Ch (B, Cs);
      Colon : Integer := -1;
      Ok    : Boolean := True;
      V0    : Character;
      Slash : Boolean;
   begin
      Ks := 0;
      Ke := 0;
      Vs := 0;
      Ve := 0;
      Err := (others => <>);
      if C0 in '[' | '{' | '&' | '*' | '!' | '?' then
         Err := Mk (Not_Supported, Line, Cs, Ce);
         return;
      end if;
      if C0 = '-' and then (Cs + 1 = Ce or else Is_Ws (Ch (B, Cs + 1))) then
         Err := Mk (Not_Supported, Line, Cs, Ce);
         return;
      end if;
      for I in Cs .. Ce - 1 loop
         if Ch (B, I) = ':' and then (I + 1 = Ce or else Is_Ws (Ch (B, I + 1)))
         then
            Colon := I;
            exit;
         end if;
      end loop;
      if Colon < 0 then
         Err := Mk (Bad_Syntax, Line, Cs, Ce);
         return;
      end if;
      Ke := Colon;
      while Ke > Cs and then Is_Ws (Ch (B, Ke - 1)) loop
         Ke := Ke - 1;
      end loop;
      Ok := Ke /= Cs;
      if Ok then
         for I in Cs .. Ke - 1 loop
            declare
               C : constant Character := Ch (B, I);
            begin
               if not (Is_Alnum (C) or else C in '_' | '.' | '-') then
                  Ok := False;
                  exit;
               end if;
            end;
         end loop;
      end if;
      if not Ok then
         Err :=
           Mk
             (Bad_Syntax,
              Line,
              Cs,
              Integer'Min (Ce, Integer'Max (Ke, Cs + 1)));
         Ke := 0;
         return;
      end if;
      Ks := Cs;
      Vs := Colon + 1;
      while Vs < Ce and then Is_Ws (Ch (B, Vs)) loop
         Vs := Vs + 1;
      end loop;
      Ve := Ce;
      if Vs = Ve then
         return;
      end if;
      V0 := Ch (B, Vs);
      if V0 in '[' | '{' | '&' | '*' | '!' | '|' | '>' | '%' | '@' | '`' then
         Err := Mk (Not_Supported, Line, Vs, Ve);
         return;
      end if;
      if V0 = '-' and then Vs + 1 < Ve and then Is_Ws (Ch (B, Vs + 1)) then
         Err := Mk (Not_Supported, Line, Vs, Ve);
         return;
      end if;
      if V0 = '"' or else V0 = ''' then
         if Ve - Vs < 2
           or else Ch (B, Ve - 1) /= V0
           or else Contains (Sub (B, Vs + 1, Ve - 1), V0)
         then
            Err := Mk (Bad_Syntax, Line, Vs, Ve);
            return;
         end if;
         Vs := Vs + 1;
         Ve := Ve - 1;
         return;
      end if;
      Slash := Contains (Sub (B, Vs, Ve), '/');
      for C of Sub (B, Vs, Ve) loop
         if not (Is_Alnum (C)
                 or else C in '_' | '.' | '+' | '-'
                 or else (Slash and then (C = '/' or else C = ' ')))
         then
            Err := Mk (Bad_Syntax, Line, Vs, Ve);
            return;
         end if;
      end loop;
   end Parse_Kv;

   procedure Scan_Yaml
     (B       : Bytes;
      Entries : in out Entry_Vectors.Vector;
      Error   : out Config_Error)
   is
      Len                                   : constant Natural := B'Length;
      Pos, Fin, Nxt, Lend, Cs, Ce, Indent  : Integer;
      Line_No                               : Natural := 0;
      Seen_Content, Seen_Doc, In_Cosmo      : Boolean := False;
      Seen_Cosmo                            : Boolean := False;
      Base, Blk                             : Integer := -1;
      Parent_S, Parent_E                    : Natural := 0;
      Has_Pend, Pend_L2                     : Boolean := False;
      Pend_Line, Pend_Ks, Pend_Ke           : Natural := 0;
      Ks, Ke, Vs, Ve                        : Natural;
      Perr                                  : Config_Error;
      Ent                                   : Entry_Rec;
      Top                                   : Boolean;

      function Pend_Error return Config_Error
      is (Mk (Bad_Syntax, Pend_Line, Pend_Ks, Pend_Ke));
   begin
      Error := (others => <>);
      Pos := 0;
      while Pos < Len loop
         Fin := Pos;
         while Fin < Len and then B (Fin) /= ASCII.LF loop
            Fin := Fin + 1;
         end loop;
         Nxt := Fin + 1;
         Lend := Fin;
         if Lend > Pos and then Ch (B, Lend - 1) = ASCII.CR then
            Lend := Lend - 1;
         end if;
         Line_No := Line_No + 1;
         Cs := Pos;
         while Cs < Lend and then Is_Ws (Ch (B, Cs)) loop
            Cs := Cs + 1;
         end loop;
         Ce := Content_End (B, Cs, Lend);
         if Ce > Cs then
            Top := Cs = Pos;
            if Top and then Sub (B, Cs, Ce) = "---" then
               if Seen_Content or else Seen_Doc then
                  Error := Mk (Bad_Syntax, Line_No, Cs, Ce);
                  return;
               end if;
               Seen_Doc := True;
            else
               Seen_Content := True;
               if Top then
                  if Has_Pend then
                     Error := Pend_Error;
                     return;
                  end if;
                  Blk := -1;
                  Parent_S := 0;
                  Parent_E := 0;
                  Base := -1;
                  declare
                     C     : constant String := Sub (B, Cs, Ce);
                     Named : Boolean :=
                       C'Length >= 5
                       and then C (C'First .. C'First + 4) = "cosmo";
                  begin
                     if Named then
                        Named := False;
                        for X of Sub (B, Cs + 5, Ce) loop
                           if not Is_Ws (X) then
                              Named := X = ':';
                              exit;
                           end if;
                        end loop;
                     end if;
                     In_Cosmo := False;
                     if Named then
                        Parse_Kv (B, Line_No, Cs, Ce, Ks, Ke, Vs, Ve, Perr);
                        if Perr.Kind /= None then
                           Error := Perr;
                           return;
                        end if;
                        if Seen_Cosmo then
                           Error := Mk (Duplicate_Section, Line_No, Ks, Ke);
                           return;
                        end if;
                        if Vs /= Ve then
                           Error := Mk (Bad_Syntax, Line_No, Vs, Ve);
                           return;
                        end if;
                        Seen_Cosmo := True;
                        In_Cosmo := True;
                     end if;
                  end;
               elsif In_Cosmo then
                  for I in Pos .. Cs - 1 loop
                     if B (I) = ASCII.HT then
                        Error := Mk (Bad_Syntax, Line_No, I, I + 1);
                        return;
                     end if;
                  end loop;
                  Indent := Cs - Pos;
                  if Base < 0 then
                     Base := Indent;
                  end if;
                  if Indent < Base then
                     Error := Mk (Bad_Syntax, Line_No, Cs, Ce);
                     return;
                  end if;
                  Ent := (Line => Line_No, others => <>);
                  if Indent = Base then
                     if Has_Pend then
                        Error := Pend_Error;
                        return;
                     end if;
                     Blk := -1;
                     Parse_Kv (B, Line_No, Cs, Ce, Ks, Ke, Vs, Ve, Perr);
                     if Perr.Kind /= None then
                        Error := Perr;
                        return;
                     end if;
                     Ent.Ks := Ks;
                     Ent.Ke := Ke;
                     Ent.Vs := Vs;
                     Ent.Ve := Ve;
                     if Vs = Ve then
                        Parent_S := Ks;
                        Parent_E := Ke;
                        Ent.Header := True;
                        Has_Pend := True;
                        Pend_L2 := False;
                        Pend_Line := Line_No;
                        Pend_Ks := Ks;
                        Pend_Ke := Ke;
                     else
                        Parent_S := 0;
                        Parent_E := 0;
                     end if;
                     Entries.Append (Ent);
                  else
                     if Blk < 0 then
                        if Has_Pend and then not Pend_L2 then
                           Blk := Indent;
                        else
                           Error := Mk (Bad_Syntax, Line_No, Cs, Ce);
                           return;
                        end if;
                     end if;
                     if Indent > Blk then
                        Parse_Kv (B, Line_No, Cs, Ce, Ks, Ke, Vs, Ve, Perr);
                        Error :=
                          Mk
                            (Too_Deep,
                             Line_No,
                             Cs,
                             (if Perr.Kind = None then Ke else Ce));
                        return;
                     end if;
                     if Indent < Blk then
                        Error := Mk (Bad_Syntax, Line_No, Cs, Ce);
                        return;
                     end if;
                     if Has_Pend then
                        Has_Pend := False;
                        if Pend_L2 then
                           Error := Pend_Error;
                           return;
                        end if;
                     end if;
                     Parse_Kv (B, Line_No, Cs, Ce, Ks, Ke, Vs, Ve, Perr);
                     if Perr.Kind /= None then
                        Error := Perr;
                        return;
                     end if;
                     if Vs = Ve then
                        Has_Pend := True;
                        Pend_L2 := True;
                        Pend_Line := Line_No;
                        Pend_Ks := Ks;
                        Pend_Ke := Ke;
                     else
                        Ent.Ks := Ks;
                        Ent.Ke := Ke;
                        Ent.Vs := Vs;
                        Ent.Ve := Ve;
                        Ent.Ps := Parent_S;
                        Ent.Pe := Parent_E;
                        Entries.Append (Ent);
                     end if;
                  end if;
               end if;
            end if;
         end if;
         Pos := Nxt;
      end loop;
      if Has_Pend then
         Error := Pend_Error;
      end if;
   end Scan_Yaml;

   procedure Scan_Env
     (B       : Bytes;
      Entries : in out Entry_Vectors.Vector;
      Error   : out Config_Error)
   is
      Len                          : constant Natural := B'Length;
      Pos, Fin, Nxt, Lend, S, Eq   : Integer;
      Ks, Ke, Vs, Ve               : Integer;
      Line_No                      : Natural := 0;
      Ent                          : Entry_Rec;
      Prefix                       : constant String := Env_Prefix;

      function Has (From, To : Integer; P : String) return Boolean
      is (To - From >= P'Length and then Sub (B, From, From + P'Length) = P);
   begin
      Error := (others => <>);
      Pos := 0;
      while Pos < Len loop
         Fin := Pos;
         while Fin < Len and then B (Fin) /= ASCII.LF loop
            Fin := Fin + 1;
         end loop;
         Nxt := Fin + 1;
         Lend := Fin;
         if Lend > Pos and then Ch (B, Lend - 1) = ASCII.CR then
            Lend := Lend - 1;
         end if;
         Line_No := Line_No + 1;
         S := Pos;
         while S < Lend and then Is_Ws (Ch (B, S)) loop
            S := S + 1;
         end loop;
         while Lend > S and then Is_Ws (Ch (B, Lend - 1)) loop
            Lend := Lend - 1;
         end loop;
         if S < Lend and then Ch (B, S) /= '#' then
            if Has (S, Lend, "export ") then
               S := S + 7;
               while S < Lend and then Is_Ws (Ch (B, S)) loop
                  S := S + 1;
               end loop;
            end if;
            if Has (S, Lend, Prefix) then
               Ks := S + Prefix'Length;
               Eq := -1;
               for I in S .. Lend - 1 loop
                  if B (I) = '=' then
                     Eq := I;
                     exit;
                  end if;
               end loop;
               if Eq < 0 then
                  Error := Mk (Bad_Syntax, Line_No, S, Lend);
                  return;
               end if;
               Ke := Eq;
               while Ke > Ks and then Is_Ws (Ch (B, Ke - 1)) loop
                  Ke := Ke - 1;
               end loop;
               Vs := Eq + 1;
               Ve := Lend;
               while Vs < Ve and then Is_Ws (Ch (B, Vs)) loop
                  Vs := Vs + 1;
               end loop;
               if Ve - Vs >= 1
                 and then (Ch (B, Vs) = '"' or else Ch (B, Vs) = ''')
               then
                  if Ve - Vs < 2 or else Ch (B, Ve - 1) /= Ch (B, Vs) then
                     Error := Mk (Bad_Syntax, Line_No, Vs, Ve);
                     return;
                  end if;
                  Vs := Vs + 1;
                  Ve := Ve - 1;
               end if;
               Ent :=
                 (Line   => Line_No,
                  Ks     => Ks,
                  Ke     => Ke,
                  Vs     => Vs,
                  Ve     => Ve,
                  Is_Env => True,
                  others => <>);
               Entries.Append (Ent);
            end if;
         end if;
         Pos := Nxt;
      end loop;
   end Scan_Env;

   procedure Scan
     (Text    : String;
      Env     : Boolean;
      Entries : out Entry_Vectors.Vector;
      Error   : out Config_Error)
   is
      B : constant Bytes := To_Bytes (Text);
   begin
      Entries.Clear;
      if Env then
         Scan_Env (B, Entries, Error);
      else
         Scan_Yaml (B, Entries, Error);
      end if;
   end Scan;
end Ricemath_Cosmo.Config;
