with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;

package body Ricemath_Cosmo.Config
  with SPARK_Mode => Off
is
   Key_Buf : constant := 96;

   function Kind_Text (Kind : Config_Error_Kind) return String
   is (case Kind is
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

   function Make_Error
     (Kind   : Config_Error_Kind;
      Line   : Natural := 0;
      Start  : Natural := 0;
      Finish : Natural := 0) return Config_Error
   is (Ok     => False,
       Kind   => Kind,
       Line   => Line,
       Start  => Start,
       Finish => Finish);

   function Message (E : Config_Error) return String is
      Img : constant String := Natural'Image (E.Line);
   begin
      return "line" & Img & ": " & Kind_Text (E.Kind);
   end Message;

   --  The same as Make_Error, with offsets that may be below 0.
   function Cerr
     (Kind : Config_Error_Kind; Line : Natural; S, E : Integer)
      return Config_Error
   is (Make_Error (Kind, Line, Natural'Max (S, 0), Natural'Max (E, 0)));

   function At_B (B : String; I : Integer) return Character
   is (if I < 0 or else I >= B'Length then ASCII.NUL else B (B'First + I));

   function Is_Ws (C : Character) return Boolean
   is (C = ' ' or else C = ASCII.HT);

   function Is_Alnum (C : Character) return Boolean
   is (C in '0' .. '9' | 'a' .. 'z' | 'A' .. 'Z');

   function Contains (B : String; S, E : Integer; C : Character) return Boolean
   is
   begin
      for I in S .. E - 1 loop
         if At_B (B, I) = C then
            return True;
         end if;
      end loop;
      return False;
   end Contains;

   function Slice (B : String; S, E : Integer) return String
   is (if S < 0 or else E > B'Length or else S >= E
       then ""
       else B (B'First + S .. B'First + E - 1));

   function Starts (B : String; S, E : Integer; P : String) return Boolean
   is (Slice (B, S, E)'Length >= P'Length
       and then Slice (B, S, E)
                  (Slice (B, S, E)'First
                   .. Slice (B, S, E)'First + P'Length - 1)
                = P);

   ------------
   -- Env_Key --
   ------------

   function Env_Key (Name : String; Ok : out Boolean) return String is
      Buf : String (1 .. Key_Buf);
      N   : Natural := 0;
      I   : Natural := Name'First;
      C   : Character;
   begin
      Ok := True;
      while I <= Name'Last loop
         C := Name (I);
         if (not Is_Alnum (C) and then C /= '_') or else N >= Key_Buf then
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

   --------------
   -- Full_Key --
   --------------

   function Full_Key
     (Text : String; E : Entry_Record; Ok : out Boolean) return String
   is
      Key    : constant String := Slice (Text, E.Ks, E.Ke);
      Parent : constant String := Slice (Text, E.Ps, E.Pe);
   begin
      Ok := True;
      if E.Env then
         return Env_Key (Key, Ok);
      end if;
      if E.Pe > E.Ps then
         if Key = "set" then
            return Parent;
         elsif Parent'Length + 1 + Key'Length > Key_Buf then
            Ok := False;
            return "";
         end if;
         return Parent & "." & Key;
      elsif Key'Length > Key_Buf then
         Ok := False;
         return "";
      end if;
      return Key;
   end Full_Key;

   --  The end of the content of [S, E) without the comment and the white
   --  space at the end.
   function Content_End (B : String; S, E : Integer) return Integer is
      Q   : Character := ASCII.NUL;
      Cut : Integer := E;
      C   : Character;
   begin
      for I in S .. E - 1 loop
         C := At_B (B, I);
         if Q /= ASCII.NUL then
            if C = Q then
               Q := ASCII.NUL;
            end if;
         elsif C = ''' or else C = '"' then
            Q := C;
         elsif C = '#' and then (I = S or else Is_Ws (At_B (B, I - 1))) then
            Cut := I;
         end if;
         exit when Cut /= E;
      end loop;
      while Cut > S and then Is_Ws (At_B (B, Cut - 1)) loop
         Cut := Cut - 1;
      end loop;
      return Cut;
   end Content_End;

   --  The index of the first `:` that ends a key in [Cs, Ce), or -1.
   function Kv_Colon (B : String; Cs, Ce : Integer) return Integer is
   begin
      for I in Cs .. Ce - 1 loop
         if At_B (B, I) = ':'
           and then (I + 1 = Ce or else Is_Ws (At_B (B, I + 1)))
         then
            return I;
         end if;
      end loop;
      return -1;
   end Kv_Colon;

   function Kv_Key_Ok (B : String; Cs, Ke : Integer) return Boolean is
   begin
      if Ke = Cs then
         return False;
      end if;
      for I in Cs .. Ke - 1 loop
         if not Is_Alnum (At_B (B, I))
           and then At_B (B, I) not in '_' | '.' | '-'
         then
            return False;
         end if;
      end loop;
      return True;
   end Kv_Key_Ok;

   function Kv_Start_Bad (B : String; Cs, Ce : Integer) return Boolean is
      C0 : constant Character := At_B (B, Cs);
   begin
      if C0 in '[' | '{' | '&' | '*' | '!' | '?' then
         return True;
      end if;
      return C0 = '-' and then (Cs + 1 = Ce or else Is_Ws (At_B (B, Cs + 1)));
   end Kv_Start_Bad;

   --  Check the value range [Vs, Ve); Rs, Re is the range inside the quotes.
   procedure Kv_Value
     (B      : String;
      Line   : Natural;
      Vs, Ve : Integer;
      Rs, Re : out Integer;
      Err    : out Config_Error)
   is
      V0    : constant Character := At_B (B, Vs);
      Slash : Boolean;
      C     : Character;
   begin
      Rs := 0;
      Re := 0;
      Err := No_Error;
      if V0 in '[' | '{' | '&' | '*' | '!' | '|' | '>' | '%' | '@' | '`'
        or else (V0 = '-'
                 and then Vs + 1 < Ve
                 and then Is_Ws (At_B (B, Vs + 1)))
      then
         Err := Cerr (Not_Supported, Line, Vs, Ve);
         return;
      end if;
      if V0 = '"' or else V0 = ''' then
         if Ve - Vs < 2
           or else At_B (B, Ve - 1) /= V0
           or else Contains (B, Vs + 1, Ve - 1, V0)
         then
            Err := Cerr (Bad_Syntax, Line, Vs, Ve);
            return;
         end if;
         Rs := Vs + 1;
         Re := Ve - 1;
         return;
      end if;
      Slash := Contains (B, Vs, Ve, '/');
      for I in Vs .. Ve - 1 loop
         C := At_B (B, I);
         if not Is_Alnum (C)
           and then C not in '_' | '.' | '+' | '-'
           and then (not Slash or else (C /= '/' and then C /= ' '))
         then
            Err := Cerr (Bad_Syntax, Line, Vs, Ve);
            return;
         end if;
      end loop;
      Rs := Vs;
      Re := Ve;
   end Kv_Value;

   --  Split [Cs, Ce) into `key: value`; an empty value range is a header.
   procedure Parse_Kv
     (B      : String;
      Line   : Natural;
      Cs, Ce : Integer;
      Ks, Ke : out Integer;
      Vs, Ve : out Integer;
      Err    : out Config_Error)
   is
      Colon : Integer;
   begin
      Ks := 0;
      Ke := 0;
      Vs := 0;
      Ve := 0;
      Err := No_Error;
      if Kv_Start_Bad (B, Cs, Ce) then
         Err := Cerr (Not_Supported, Line, Cs, Ce);
         return;
      end if;
      Colon := Kv_Colon (B, Cs, Ce);
      if Colon < 0 then
         Err := Cerr (Bad_Syntax, Line, Cs, Ce);
         return;
      end if;
      Ke := Colon;
      while Ke > Cs and then Is_Ws (At_B (B, Ke - 1)) loop
         Ke := Ke - 1;
      end loop;
      if not Kv_Key_Ok (B, Cs, Ke) then
         Err :=
           Cerr
             (Bad_Syntax,
              Line,
              Cs,
              Integer'Min (Integer'Max (Ke, Cs + 1), Ce));
         Ke := 0;
         return;
      end if;
      Ks := Cs;
      Vs := Colon + 1;
      while Vs < Ce and then Is_Ws (At_B (B, Vs)) loop
         Vs := Vs + 1;
      end loop;
      if Vs = Ce then
         Ve := Ce;
         return;
      end if;
      declare
         Rs, Re : Integer;
      begin
         Kv_Value (B, Line, Vs, Ce, Rs, Re, Err);
         Vs := Rs;
         Ve := Re;
         if not Err.Ok then
            Ks := 0;
            Ke := 0;
         end if;
      end;
   end Parse_Kv;

   function Is_Cosmo_Header (B : String; Cs, Ce : Integer) return Boolean is
   begin
      if Ce - Cs < 5 or else Slice (B, Cs, Cs + 5) /= "cosmo" then
         return False;
      end if;
      for I in Cs + 5 .. Ce - 1 loop
         if not Is_Ws (At_B (B, I)) then
            return At_B (B, I) = ':';
         end if;
      end loop;
      return False;
   end Is_Cosmo_Header;

   ----------
   -- Scan --
   ----------

   type Pending is record
      Active : Boolean := False;
      Level2 : Boolean := False;
      Line   : Natural := 0;
      Ks, Ke : Natural := 0;
   end record;

   procedure Scan_Yaml
     (B       : String;
      Stop    : Natural;
      Entries : in out Entry_Vectors.Vector;
      Err     : out Config_Error)
   is
      Line_No                : Natural := 0;
      Seen_Content, Seen_Doc : Boolean := False;
      In_Cosmo, Seen_Cos     : Boolean := False;
      Base, Blk              : Integer := -1;
      Parent_S, Parent_E     : Natural := 0;
      Pend                   : Pending;

      function Pend_Err return Config_Error
      is (Cerr (Bad_Syntax, Pend.Line, Pend.Ks, Pend.Ke));

      procedure Top_Line (Cs, Ce : Integer; E : out Config_Error) is
         Ks, Ke, Vs, Ve : Integer;
      begin
         E := No_Error;
         if Pend.Active then
            E := Pend_Err;
            return;
         end if;
         Blk := -1;
         Parent_S := 0;
         Parent_E := 0;
         Base := -1;
         In_Cosmo := False;
         if not Is_Cosmo_Header (B, Cs, Ce) then
            return;
         end if;
         Parse_Kv (B, Line_No, Cs, Ce, Ks, Ke, Vs, Ve, E);
         if not E.Ok then
            return;
         elsif Seen_Cos then
            E := Cerr (Duplicate_Section, Line_No, Ks, Ke);
         elsif Vs /= Ve then
            E := Cerr (Bad_Syntax, Line_No, Vs, Ve);
         else
            Seen_Cos := True;
            In_Cosmo := True;
         end if;
      end Top_Line;

      procedure Base_Line (Cs, Ce : Integer; E : out Config_Error) is
         Ks, Ke, Vs, Ve : Integer;
         Ent            : Entry_Record;
      begin
         E := No_Error;
         if Pend.Active then
            E := Pend_Err;
            return;
         end if;
         Blk := -1;
         Parse_Kv (B, Line_No, Cs, Ce, Ks, Ke, Vs, Ve, E);
         if not E.Ok then
            return;
         end if;
         Ent :=
           (Line   => Line_No,
            Ks     => Ks,
            Ke     => Ke,
            Vs     => Vs,
            Ve     => Ve,
            others => <>);
         if Vs = Ve then
            Parent_S := Ks;
            Parent_E := Ke;
            Ent.Header := True;
            Pend := (True, False, Line_No, Ks, Ke);
         else
            Parent_S := 0;
            Parent_E := 0;
         end if;
         Entries.Append (Ent);
      end Base_Line;

      procedure Block_Line (Indent, Cs, Ce : Integer; E : out Config_Error) is
         Ks, Ke, Vs, Ve : Integer;
         Kend           : Integer;
         Probe          : Config_Error;
         P              : Pending;
      begin
         E := No_Error;
         if Blk < 0 then
            if not Pend.Active or else Pend.Level2 then
               E := Cerr (Bad_Syntax, Line_No, Cs, Ce);
               return;
            end if;
            Blk := Indent;
         end if;
         if Indent > Blk then
            Kend := Ce;
            Parse_Kv (B, Line_No, Cs, Ce, Ks, Ke, Vs, Ve, Probe);
            if Probe.Ok then
               Kend := Ke;
            end if;
            E := Cerr (Too_Deep, Line_No, Cs, Kend);
            return;
         elsif Indent < Blk then
            E := Cerr (Bad_Syntax, Line_No, Cs, Ce);
            return;
         end if;
         if Pend.Active then
            P := Pend;
            Pend := (others => <>);
            if P.Level2 then
               E := Cerr (Bad_Syntax, P.Line, P.Ks, P.Ke);
               return;
            end if;
         end if;
         Parse_Kv (B, Line_No, Cs, Ce, Ks, Ke, Vs, Ve, E);
         if not E.Ok then
            return;
         end if;
         if Vs = Ve then
            Pend := (True, True, Line_No, Ks, Ke);
         else
            Entries.Append
              (Entry_Record'
                 (Line   => Line_No,
                  Ks     => Ks,
                  Ke     => Ke,
                  Vs     => Vs,
                  Ve     => Ve,
                  Ps     => Parent_S,
                  Pe     => Parent_E,
                  others => <>));
         end if;
      end Block_Line;

      procedure Nested_Line (Pos, Cs, Ce : Integer; E : out Config_Error) is
         Indent : Integer;
      begin
         E := No_Error;
         for I in Pos .. Cs - 1 loop
            if At_B (B, I) = ASCII.HT then
               E := Cerr (Bad_Syntax, Line_No, I, I + 1);
               return;
            end if;
         end loop;
         Indent := Cs - Pos;
         if Base < 0 then
            Base := Indent;
         end if;
         if Indent < Base then
            E := Cerr (Bad_Syntax, Line_No, Cs, Ce);
         elsif Indent = Base then
            Base_Line (Cs, Ce, E);
         else
            Block_Line (Indent, Cs, Ce, E);
         end if;
      end Nested_Line;

      procedure One_Line (Pos, Cs, Ce : Integer; E : out Config_Error) is
         Top : constant Boolean := Cs = Pos;
      begin
         E := No_Error;
         if Top and then Slice (B, Cs, Ce) = "---" then
            if Seen_Content or else Seen_Doc then
               E := Cerr (Bad_Syntax, Line_No, Cs, Ce);
            else
               Seen_Doc := True;
            end if;
            return;
         end if;
         Seen_Content := True;
         if Top then
            Top_Line (Cs, Ce, E);
         elsif In_Cosmo then
            Nested_Line (Pos, Cs, Ce, E);
         end if;
      end One_Line;

      Pos, Stop_At, Next, Lend, Cs, Ce : Integer := 0;
      E                                : Config_Error;
   begin
      Err := No_Error;
      Pos := 0;
      while Pos < B'Length loop
         Stop_At := Pos;
         while Stop_At < B'Length and then At_B (B, Stop_At) /= ASCII.LF loop
            Stop_At := Stop_At + 1;
         end loop;
         Next := Stop_At + 1;
         Lend := Stop_At;
         if Lend > Pos and then At_B (B, Lend - 1) = ASCII.CR then
            Lend := Lend - 1;
         end if;
         Line_No := Line_No + 1;
         if Stop /= 0 and then Line_No >= Stop then
            return;
         end if;
         Cs := Pos;
         while Cs < Lend and then Is_Ws (At_B (B, Cs)) loop
            Cs := Cs + 1;
         end loop;
         Ce := Content_End (B, Cs, Lend);
         if Ce > Cs then
            One_Line (Pos, Cs, Ce, E);
            if not E.Ok then
               Err := E;
               return;
            end if;
         end if;
         Pos := Next;
      end loop;
      if Pend.Active and then Stop = 0 then
         Err := Pend_Err;
      end if;
   end Scan_Yaml;

   procedure Env_Line
     (B        : String;
      Line_No  : Natural;
      S0, Lend : Integer;
      Entries  : in out Entry_Vectors.Vector;
      Err      : out Config_Error)
   is
      S, Ks, Ke, Vs, Ve, Eq : Integer;
      Q                     : Character;
   begin
      Err := No_Error;
      S := S0;
      if Starts (B, S, Lend, "export ") then
         S := S + 7;
         while S < Lend and then Is_Ws (At_B (B, S)) loop
            S := S + 1;
         end loop;
      end if;
      if not Starts (B, S, Lend, Env_Prefix) then
         return;
      end if;
      Ks := S + Env_Prefix'Length;
      Eq := -1;
      for I in S .. Lend - 1 loop
         if At_B (B, I) = '=' then
            Eq := I;
            exit;
         end if;
      end loop;
      if Eq < 0 then
         Err := Cerr (Bad_Syntax, Line_No, S, Lend);
         return;
      end if;
      Ke := Eq;
      while Ke > Ks and then Is_Ws (At_B (B, Ke - 1)) loop
         Ke := Ke - 1;
      end loop;
      Vs := Eq + 1;
      Ve := Lend;
      while Vs < Ve and then Is_Ws (At_B (B, Vs)) loop
         Vs := Vs + 1;
      end loop;
      if Ve - Vs >= 1 and then At_B (B, Vs) in '"' | ''' then
         Q := At_B (B, Vs);
         if Ve - Vs < 2 or else At_B (B, Ve - 1) /= Q then
            Err := Cerr (Bad_Syntax, Line_No, Vs, Ve);
            return;
         end if;
         Vs := Vs + 1;
         Ve := Ve - 1;
      end if;
      Entries.Append
        (Entry_Record'
           (Line   => Line_No,
            Ks     => Ks,
            Ke     => Ke,
            Vs     => Vs,
            Ve     => Ve,
            Env    => True,
            others => <>));
   end Env_Line;

   procedure Scan_Env
     (B       : String;
      Stop    : Natural;
      Entries : in out Entry_Vectors.Vector;
      Err     : out Config_Error)
   is
      Pos, Fin, Lend, S : Integer := 0;
      Line_No           : Natural := 0;
      E                 : Config_Error;
   begin
      Err := No_Error;
      while Pos < B'Length loop
         Fin := Pos;
         while Fin < B'Length and then At_B (B, Fin) /= ASCII.LF loop
            Fin := Fin + 1;
         end loop;
         Lend := Fin;
         if Lend > Pos and then At_B (B, Lend - 1) = ASCII.CR then
            Lend := Lend - 1;
         end if;
         Line_No := Line_No + 1;
         if Stop /= 0 and then Line_No >= Stop then
            return;
         end if;
         S := Pos;
         while S < Lend and then Is_Ws (At_B (B, S)) loop
            S := S + 1;
         end loop;
         while Lend > S and then Is_Ws (At_B (B, Lend - 1)) loop
            Lend := Lend - 1;
         end loop;
         if S < Lend and then At_B (B, S) /= '#' then
            Env_Line (B, Line_No, S, Lend, Entries, E);
            if not E.Ok then
               Err := E;
               return;
            end if;
         end if;
         Pos := Fin + 1;
      end loop;
   end Scan_Env;

   procedure Scan
     (Text    : String;
      Env     : Boolean;
      Stop    : Natural;
      Entries : out Entry_Vectors.Vector;
      Err     : out Config_Error) is
   begin
      Entries.Clear;
      if Env then
         Scan_Env (Text, Stop, Entries, Err);
      else
         Scan_Yaml (Text, Stop, Entries, Err);
      end if;
   end Scan;

   -------------
   -- Numbers --
   -------------

   function Fraction
     (Num, Den : Long_Long_Integer; Ok : out Boolean) return Long_Float
   is
      Lim : constant Long_Long_Integer := Fraction_Limit;
   begin
      Ok :=
        Den >= 1 and then Den <= Lim and then Num >= -Lim and then Num <= Lim;
      if not Ok then
         return 0.0;
      end if;
      return Long_Float (Num) / Long_Float (Den);
   end Fraction;

   function All_Digits (T : String) return Boolean is
   begin
      if T'Length = 0 then
         return False;
      end if;
      for C of T loop
         if C not in '0' .. '9' then
            return False;
         end if;
      end loop;
      return True;
   end All_Digits;

   function Parse_Fraction (V : String; Value : out Long_Float) return Boolean
   is
      Slash : Natural := 0;
      Neg   : Boolean := False;
      P_Lo  : Natural;
      Ok    : Boolean;
   begin
      Value := 0.0;
      for I in V'Range loop
         if V (I) = '/' then
            Slash := I;
            exit;
         end if;
      end loop;
      P_Lo := V'First;
      if P_Lo < Slash and then V (P_Lo) in '-' | '+' then
         Neg := V (P_Lo) = '-';
         P_Lo := P_Lo + 1;
      end if;
      declare
         P : constant String := V (P_Lo .. Slash - 1);
         Q : constant String := V (Slash + 1 .. V'Last);
      begin
         if not All_Digits (P)
           or else not All_Digits (Q)
           or else P'Length > 18
           or else Q'Length > 18
         then
            return False;
         end if;
         declare
            Pn : constant Long_Long_Integer := Long_Long_Integer'Value (P);
            Qn : constant Long_Long_Integer := Long_Long_Integer'Value (Q);
         begin
            Value := Fraction ((if Neg then -Pn else Pn), Qn, Ok);
            return Ok;
         end;
      end;
   end Parse_Fraction;

   --  Move I past a run of decimal digits of V.
   procedure Skip_Digits (V : String; I : in out Natural) is
   begin
      while I <= V'Last and then V (I) in '0' .. '9' loop
         I := I + 1;
      end loop;
   end Skip_Digits;

   --  Read an exponent part that starts after the letter; False if bad.
   function Scan_Exponent (V : String; I : in out Natural) return Boolean is
   begin
      if I <= V'Last and then V (I) in '+' | '-' then
         I := I + 1;
      end if;
      if I > V'Last or else V (I) not in '0' .. '9' then
         return False;
      end if;
      Skip_Digits (V, I);
      return True;
   end Scan_Exponent;

   --  Make the value from the checked parts of V.
   function Convert_Number
     (V      : String;
      Neg    : Boolean;
      Int_S  : Natural;
      Int_E  : Integer;
      Frac_S : Natural;
      Frac_E : Natural;
      Exp_S  : Natural;
      Value  : out Long_Float) return Boolean
   is
      Ip : constant String :=
        (if Int_E >= Int_S then V (Int_S .. Int_E) else "0");
      Fp : constant String :=
        (if Frac_S > 0 and then Frac_E >= Frac_S
         then V (Frac_S .. Frac_E)
         else "0");
      Ep : constant String :=
        (if Exp_S > 0 then "E" & V (Exp_S .. V'Last) else "");
   begin
      Value :=
        Long_Float'Value ((if Neg then "-" else "") & Ip & "." & Fp & Ep);
      return Value in -Long_Float'Last .. Long_Float'Last;
   exception
      when Constraint_Error =>
         Value := 0.0;
         return False;
   end Convert_Number;

   function Parse_Number (V : String; Value : out Long_Float) return Boolean is
      I      : Natural := V'First;
      Neg    : Boolean := False;
      Int_S  : Natural;
      Frac_S : Natural := 0;
      Frac_E : Natural := 0;
      Exp_S  : Natural := 0;
   begin
      Value := 0.0;
      if (for some C of V => C = '/') then
         return Parse_Fraction (V, Value);
      elsif V'Length = 0 or else (for some C of V => C in '_' | ' ' | ASCII.HT)
      then
         return False;
      end if;
      if V (I) in '+' | '-' then
         Neg := V (I) = '-';
         I := I + 1;
      end if;
      Int_S := I;
      Skip_Digits (V, I);
      declare
         Int_E : constant Integer := I - 1;
      begin
         if I <= V'Last and then V (I) = '.' then
            I := I + 1;
            Frac_S := I;
            Skip_Digits (V, I);
            Frac_E := I - 1;
         end if;
         if Int_E < Int_S and then (Frac_S = 0 or else Frac_E < Frac_S) then
            return False;
         end if;
         if I <= V'Last and then V (I) in 'e' | 'E' then
            I := I + 1;
            Exp_S := I;
            if not Scan_Exponent (V, I) then
               return False;
            end if;
         end if;
         if I <= V'Last then
            return False;
         end if;
         return
           Convert_Number
             (V, Neg, Int_S, Int_E, Frac_S, Frac_E, Exp_S, Value);
      end;
   end Parse_Number;

   --  Digits and decimal exponent of abs V, shortest that reads back.
   procedure Digits_Of
     (V : Long_Float; Dig : out String; N : out Natural; Exp : out Integer)
   is
      Buf  : String (1 .. 40);
      A    : constant Long_Float := abs V;
      E_At : Natural;
   begin
      Dig := [others => '0'];
      N := 1;
      Exp := 0;
      if A = 0.0 then
         return;
      end if;
      for Aft in 1 .. 16 loop
         Ada.Long_Float_Text_IO.Put (Buf, A, Aft => Aft, Exp => 2);
         declare
            T    : constant String :=
              Ada.Strings.Fixed.Trim (Buf, Ada.Strings.Both);
            Back : Long_Float;
            Ok   : constant Boolean := Parse_Number (T, Back);
         begin
            if (Ok and then Back = A) or else Aft = 16 then
               E_At := 0;
               for I in T'Range loop
                  if T (I) = 'E' then
                     E_At := I;
                  end if;
               end loop;
               N := 0;
               for I in T'First .. E_At - 1 loop
                  if T (I) /= '.' then
                     N := N + 1;
                     Dig (N) := T (I);
                  end if;
               end loop;
               while N > 1 and then Dig (N) = '0' loop
                  N := N - 1;
               end loop;
               Exp := Integer'Value (T (E_At + 1 .. T'Last));
               return;
            end if;
         end;
      end loop;
   end Digits_Of;

   function Shortest_Digits (V : Long_Float) return Natural is
      Dig : String (1 .. 40);
      N   : Natural;
      E   : Integer;
   begin
      Digits_Of (V, Dig, N, E);
      return N;
   end Shortest_Digits;

   function Shortest (V : Long_Float) return String is
      Dig  : String (1 .. 40);
      N    : Natural;
      E    : Integer;
      Neg  : constant Boolean := Long_Float'Copy_Sign (1.0, V) < 0.0;
      Sign : constant String := (if Neg then "-" else "");
      Pt   : Integer;
   begin
      Digits_Of (V, Dig, N, E);
      if V = 0.0 then
         return Sign & "0";
      end if;
      Pt := E + 1;
      if Pt <= 0 then
         return Sign & "0." & (1 .. -Pt => '0') & Dig (1 .. N);
      elsif Pt >= N then
         return Sign & Dig (1 .. N) & (1 .. Pt - N => '0');
      end if;
      return Sign & Dig (1 .. Pt) & "." & Dig (Pt + 1 .. N);
   end Shortest;

   procedure Fraction_Text
     (V : Long_Float; P, Q : out Long_Long_Integer; Found : out Boolean)
   is
      X  : Long_Float;
      F  : Long_Float;
      Ok : Boolean;
   begin
      P := 0;
      Q := 0;
      Found := False;
      if abs V >= 4.5e15
        or else V = Long_Float'Rounding (V)
        or else Shortest_Digits (V) <= 15
      then
         return;
      end if;
      for Den in 1 .. 100_000 loop
         X := V * Long_Float (Den);
         exit when abs X > 9.0e15;
         P :=
           Long_Long_Integer
             (Long_Float'Truncation (X + (if X < 0.0 then -0.5 else 0.5)));
         Q := Long_Long_Integer (Den);
         F := Fraction (P, Q, Ok);
         if Ok and then F = V then
            Found := True;
            return;
         end if;
      end loop;
      P := 0;
      Q := 0;
   end Fraction_Text;
end Ricemath_Cosmo.Config;
